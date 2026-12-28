#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::AI::MachineLearning::DirectML::*;
use windows::Win32::AI::MachineLearning::WinML::*;
use windows::Win32::Data::HtmlHelp::*;
use windows::Win32::Globalization::*;
use windows::Win32::NetworkManagement::NetManagement::*;
use windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::*;
use windows::Win32::NetworkManagement::NetworkPolicyServer::*;
use windows::Win32::NetworkManagement::WiFi::*;
use windows::Win32::NetworkManagement::WindowsConnectNow::*;
use windows::Win32::Networking::NetworkListManager::*;
use windows::Win32::Networking::RemoteDifferentialCompression::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Networking::WinInet::*;
use windows::Win32::Security::Authentication::Identity::Provider::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::Security::ExtensibleAuthenticationProtocol::*;
use windows::Win32::System::AddressBook::*;
use windows::Win32::System::Antimalware::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Com::CallObj::*;
use windows::Win32::System::Com::ChannelCredentials::*;
use windows::Win32::System::Com::StructuredStorage::*;
use windows::Win32::System::Com::Urlmon::*;
use windows::Win32::System::DeploymentServices::*;
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::Diagnostics::Etw::*;
use windows::Win32::System::EventNotificationService::*;
use windows::Win32::System::Iis::*;
use windows::Win32::System::ParentalControls::*;
use windows::Win32::System::RemoteManagement::*;
use windows::Win32::System::SecurityCenter::*;
use windows::Win32::System::SettingsManagementInfrastructure::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::WindowsProgramming::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IComprehensiveSpellCheckProvider,
    IEnumCodePage,
    IEnumRfc1766,
    IEnumScript,
    IEnumSpellingError,
    IMLangCodePages,
    IMLangConvertCharset,
    IMLangFontLink,
    IMLangFontLink2,
    IMLangLineBreakConsole,
    IMLangString,
    IMLangStringAStr,
    IMLangStringBufA,
    IMLangStringBufW,
    IMLangStringWStr,
    IMultiLanguage,
    IMultiLanguage2,
    IMultiLanguage3,
    IOptionDescription,
    ISpellCheckProvider,
    ISpellCheckProviderFactory,
    ISpellChecker,
    ISpellChecker2,
    ISpellCheckerChangedEventHandler,
    ISpellCheckerFactory,
    ISpellingError,
    IUserDictionariesRegistrar,
    IABContainer,
    IMAPIContainer,
    IMAPIProp,
    IAddrBook,
    IDistList,
    IMAPIAdviseSink,
    IMAPIControl,
    IMAPIFolder,
    IMAPIProgress,
    IMAPIStatus,
    IMAPITable,
    IMessage,
    IMsgStore,
    IPropData,
    IProviderAdmin,
    ITableData,
    IWABExtInit,
    IWABObject,
    IWdsTransportCacheable,
    IDispatch,
    IWdsTransportClient,
    IWdsTransportCollection,
    IWdsTransportConfigurationManager,
    IWdsTransportConfigurationManager2,
    IWdsTransportContent,
    IWdsTransportContentProvider,
    IWdsTransportDiagnosticsPolicy,
    IWdsTransportManager,
    IWdsTransportMulticastSessionPolicy,
    IWdsTransportNamespace,
    IWdsTransportNamespaceManager,
    IWdsTransportNamespaceScheduledCast,
    IWdsTransportNamespaceScheduledCastAutoStart,
    IWdsTransportServer,
    IWdsTransportServer2,
    IWdsTransportServicePolicy,
    IWdsTransportServicePolicy2,
    IWdsTransportSession,
    IWdsTransportSetupManager,
    IWdsTransportSetupManager2,
    IWdsTransportTftpClient,
    IWdsTransportTftpManager,
    IBindCallbackRedirect,
    IBindHttpSecurity,
    IBindProtocol,
    ICatalogFileInfo,
    ICodeInstall,
    IWindowForBindingUI,
    IDataFilter,
    IEncodingFilterFactory,
    IGetBindHandle,
    IHttpNegotiate,
    IHttpNegotiate2,
    IHttpNegotiate3,
    IHttpSecurity,
    IInternetBindInfo,
    IInternetBindInfoEx,
    IInternetHostSecurityManager,
    IInternetPriority,
    IInternetProtocol,
    IInternetProtocolRoot,
    IInternetProtocolEx,
    IInternetProtocolInfo,
    IInternetProtocolSink,
    IInternetProtocolSinkStackable,
    IInternetSecurityManager,
    IInternetSecurityManagerEx,
    IInternetSecurityManagerEx2,
    IInternetSecurityMgrSite,
    IInternetSession,
    IInternetThreadSwitch,
    IInternetZoneManager,
    IInternetZoneManagerEx,
    IInternetZoneManagerEx2,
    IMonikerProp,
    IPersistMoniker,
    ISoftDistExt,
    IUriBuilderFactory,
    IUriContainer,
    IWinInetCacheHints,
    IWinInetCacheHints2,
    IWinInetFileStream,
    IWinInetHttpInfo,
    IWinInetInfo,
    IWinInetHttpTimeouts,
    IWrappedProtocol,
    IZoneIdentifier,
    IZoneIdentifier2,
    IEnumNetCfgBindingInterface,
    IEnumNetCfgBindingPath,
    IEnumNetCfgComponent,
    INetCfg,
    INetCfgBindingInterface,
    INetCfgBindingPath,
    INetCfgClass,
    INetCfgClassSetup,
    INetCfgClassSetup2,
    INetCfgComponent,
    INetCfgComponentBindings,
    INetCfgComponentControl,
    INetCfgComponentNotifyBinding,
    INetCfgComponentNotifyGlobal,
    INetCfgComponentPropertyUi,
    INetCfgComponentSetup,
    INetCfgComponentSysPrep,
    INetCfgComponentUpperEdge,
    INetCfgLock,
    INetCfgPnpReconfigCallback,
    INetCfgSysPrep,
    INetLanConnectionUiInfo,
    INetRasConnectionIpUiInfo,
    IProvisioningDomain,
    IProvisioningProfileWireless,
    IItemEnumerator,
    ISettingsContext,
    ISettingsEngine,
    ISettingsIdentity,
    ISettingsItem,
    ISettingsNamespace,
    ISettingsResult,
    ITargetInfo,
    AsyncIAssociatedIdentityProvider,
    AsyncIConnectedIdentityProvider,
    AsyncIIdentityAdvise,
    AsyncIIdentityAuthentication,
    AsyncIIdentityProvider,
    AsyncIIdentityStore,
    AsyncIIdentityStoreEx,
    IAssociatedIdentityProvider,
    IConnectedIdentityProvider,
    IIdentityAdvise,
    IIdentityAuthentication,
    IIdentityProvider,
    IIdentityStore,
    IIdentityStoreEx,
    IDirectWriterLock,
    IEnumSTATPROPSETSTG,
    IEnumSTATPROPSTG,
    IEnumSTATSTG,
    IFillLockBytes,
    ILayoutStorage,
    ILockBytes,
    IPersistStorage,
    IPersist,
    IPropertyBag,
    IPropertyBag2,
    IPropertySetStorage,
    IPropertyStorage,
    IRootStorage,
    IStorage,
    IWSMan,
    IWSManConnectionOptions,
    IWSManConnectionOptionsEx,
    IWSManConnectionOptionsEx2,
    IWSManEnumerator,
    IWSManEx,
    IWSManEx2,
    IWSManEx3,
    IWSManInternal,
    IWSManResourceLocator,
    IWSManSession,
    AsyncIFtpAuthenticationProvider,
    AsyncIFtpAuthorizationProvider,
    AsyncIFtpHomeDirectoryProvider,
    AsyncIFtpLogProvider,
    AsyncIFtpPostprocessProvider,
    AsyncIFtpPreprocessProvider,
    AsyncIFtpRoleProvider,
    AsyncIMSAdminBaseSinkW,
    IADMEXT,
    IFtpAuthenticationProvider,
    IFtpAuthorizationProvider,
    IFtpHomeDirectoryProvider,
    IFtpLogProvider,
    IFtpPostprocessProvider,
    IFtpPreprocessProvider,
    IFtpProviderConstruct,
    IFtpRoleProvider,
    IMSAdminBase2W,
    IMSAdminBaseW,
    IMSAdminBase3W,
    IMSAdminBaseSinkW,
    IMSImpExpHelpW,
    IFindSimilarResults,
    IRdcComparator,
    IRdcFileReader,
    IRdcFileWriter,
    IRdcGenerator,
    IRdcGeneratorFilterMaxParameters,
    IRdcGeneratorParameters,
    IRdcLibrary,
    IRdcSignatureReader,
    IRdcSimilarityGenerator,
    ISimilarity,
    ISimilarityFileIdTable,
    ISimilarityReportProgress,
    ISimilarityTableDumpState,
    ISimilarityTraitsMappedView,
    ISimilarityTraitsMapping,
    ISimilarityTraitsTable,
    ICertSrvSetup,
    ICertSrvSetupKeyInformation,
    ICertSrvSetupKeyInformationCollection,
    ICertificateEnrollmentPolicyServerSetup,
    ICertificateEnrollmentServerSetup,
    IMSCEPSetup,
    IMLOperatorAttributes,
    IMLOperatorKernel,
    IMLOperatorKernelContext,
    IMLOperatorKernelCreationContext,
    IMLOperatorKernelFactory,
    IMLOperatorRegistry,
    IMLOperatorShapeInferenceContext,
    IMLOperatorShapeInferrer,
    IMLOperatorTensor,
    IMLOperatorTensorShapeDescription,
    IMLOperatorTypeInferenceContext,
    IMLOperatorTypeInferrer,
    IWinMLEvaluationContext,
    IWinMLModel,
    IWinMLRuntime,
    IWinMLRuntimeFactory,
    IITDatabase,
    IITPropList,
    IPersistStreamInit,
    IITResultSet,
    IStemSink,
    IStemmerConfig,
    IWordBreakerConfig,
    IEnumNetworkConnections,
    IEnumNetworks,
    INetwork,
    INetwork2,
    INetworkConnection,
    INetworkConnection2,
    INetworkConnectionCost,
    INetworkConnectionCostEvents,
    INetworkConnectionEvents,
    INetworkCostManager,
    INetworkCostManagerEvents,
    INetworkEvents,
    INetworkListManager,
    INetworkListManagerEvents,
    IDot11AdHocInterface,
    IDot11AdHocInterfaceNotificationSink,
    IDot11AdHocManager,
    IDot11AdHocManagerNotificationSink,
    IDot11AdHocNetwork,
    IDot11AdHocNetworkNotificationSink,
    IDot11AdHocSecuritySettings,
    IEnumDot11AdHocInterfaces,
    IEnumDot11AdHocNetworks,
    IEnumDot11AdHocSecuritySettings,
    ISdo,
    ISdoCollection,
    ISdoDictionaryOld,
    ISdoMachine,
    ISdoMachine2,
    ISdoServiceControl,
    ITemplateSdo,
    ICallFrame,
    ICallFrameEvents,
    ICallFrameWalker,
    ICallIndirect,
    ICallInterceptor,
    ICallUnmarshal,
    IInterfaceRelated,
    ICameraUIControl,
    ICameraUIControlEventCallback,
    IClipServiceNotificationHelper,
    IContainerActivationHelper,
    IDefaultBrowserSyncSettings,
    IDeleteBrowsingHistory,
    IEditionUpgradeBroker,
    IEditionUpgradeHelper,
    IFClipNotificationHelper,
    IWindowsLockModeHelper,
    IDMLBindingTable,
    IDMLDeviceChild,
    IDMLObject,
    IDMLCommandRecorder,
    IDMLDebugDevice,
    IDMLDevice,
    IDMLDevice1,
    IDMLDispatchable,
    IDMLPageable,
    IDMLOperatorInitializer,
    IDebugExtendedProperty,
    IDebugProperty,
    IDebugPropertyEnumType_All,
    IEnumDebugExtendedPropertyInfo,
    IEnumDebugPropertyInfo,
    IObjectSafety,
    IPerPropertyBrowsing2,
    ITraceEvent,
    ITraceEventCallback,
    ITraceRelogger,
    INetDiagExtensibleHelper,
    INetDiagHelper,
    INetDiagHelperEx,
    INetDiagHelperInfo,
    INetDiagHelperUtilFactory,
    IWinHttpRequest,
    IWinHttpRequestEvents,
    IAccountingProviderConfig,
    IAuthenticationProviderConfig,
    IEAPProviderConfig,
    IEAPProviderConfig2,
    IEAPProviderConfig3,
    IRouterProtocolConfig,
    ISensLogon,
    ISensLogon2,
    ISensNetwork,
    ISensOnNow,
    IWSCDefaultProduct,
    IWSCProductList,
    IWscProduct,
    IWscProduct2,
    IWscProduct3,
    IWPCGamesSettings,
    IWPCSettings,
    IWPCProviderConfig,
    IWPCProviderState,
    IWPCProviderSupport,
    IWPCWebSettings,
    IWindowsParentalControls,
    IWindowsParentalControlsCore,
    IDialBranding,
    IDialEngine,
    IDialEventSink,
    IProofOfPossessionCookieInfoManager,
    IProofOfPossessionCookieInfoManager2,
    IWCNConnectNotify,
    IWCNDevice,
    IAmsiStream,
    IAntimalware,
    IAntimalware2,
    IAntimalwareProvider,
    IAntimalwareProvider2,
    IAntimalwareUacProvider,
    IRtwqAsyncCallback,
    IRtwqAsyncResult,
    IRtwqPlatformEvents,
    IChannelCredentials
)]
#[derive(Default)]
struct SystemNetworkContractMock {
    invocations: AtomicUsize,
}

impl SystemNetworkContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(SystemNetworkContractMock_Impl);

impl IComprehensiveSpellCheckProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ComprehensiveCheck(&self, text: &windows_core::PCWSTR) -> windows_core::Result<IEnumSpellingError>;);
}

impl IEnumCodePage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Clone(&self, ppenum: *const Option<windows::Win32::Globalization::IEnumCodePage>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut windows::Win32::Globalization::MIMECPINFO, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
}

impl IEnumRfc1766_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Clone(&self, ppenum: *const Option<windows::Win32::Globalization::IEnumRfc1766>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut windows::Win32::Globalization::RFC1766INFO, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
}

impl IEnumScript_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Clone(&self, ppenum: *const Option<windows::Win32::Globalization::IEnumScript>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut windows::Win32::Globalization::SCRIPTINFO, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
}

impl IEnumSpellingError_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn Next(&self, value: windows_core::OutRef<'_, ISpellingError>) -> windows_core::HRESULT;);
}

impl IMLangCodePages_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCharCodePages(&self, chsrc: u16) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetStrCodePages(&self, pszsrc: &windows_core::PCWSTR, cchsrc: i32, dwprioritycodepages: u32, pdwcodepages: *mut u32, pcchcodepages: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CodePageToCodePages(&self, ucodepage: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CodePagesToCodePage(&self, dwcodepages: u32, udefaultcodepage: u32) -> windows_core::Result<u32>;);
}

impl IMLangConvertCharset_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, uisrccodepage: u32, uidstcodepage: u32, dwproperty: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSourceCodePage(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDestinationCodePage(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetProperty(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn DoConversion(&self, psrcstr: *const u8, pcsrcsize: *mut u32, pdststr: *mut u8, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DoConversionToUnicode(&self, psrcstr: &windows_core::PCSTR, pcsrcsize: *mut u32, pdststr: windows_core::PWSTR, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DoConversionFromUnicode(&self, psrcstr: &windows_core::PCWSTR, pcsrcsize: *mut u32, pdststr: windows_core::PSTR, pcdstsize: *mut u32) -> windows_core::Result<()>;);
}

impl IMLangFontLink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetFontCodePages(&self, hdc: windows::Win32::Graphics::Gdi::HDC, hfont: windows::Win32::Graphics::Gdi::HFONT, pdwcodepages: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MapFont(&self, hdc: windows::Win32::Graphics::Gdi::HDC, dwcodepages: u32, hsrcfont: windows::Win32::Graphics::Gdi::HFONT, phdestfont: *mut windows::Win32::Graphics::Gdi::HFONT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseFont(&self, hfont: windows::Win32::Graphics::Gdi::HFONT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResetFontMapping(&self) -> windows_core::Result<()>;);
}

impl IMLangFontLink2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetFontCodePages(&self, hdc: windows::Win32::Graphics::Gdi::HDC, hfont: windows::Win32::Graphics::Gdi::HFONT, pdwcodepages: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseFont(&self, hfont: windows::Win32::Graphics::Gdi::HFONT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResetFontMapping(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MapFont(&self, hdc: windows::Win32::Graphics::Gdi::HDC, dwcodepages: u32, chsrc: u16, pfont: *mut windows::Win32::Graphics::Gdi::HFONT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFontUnicodeRanges(&self, hdc: windows::Win32::Graphics::Gdi::HDC, puiranges: *const u32, puranges: *mut windows::Win32::Globalization::UNICODERANGE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetScriptFontInfo(&self, sid: u8, dwflags: u32, puifonts: *mut u32, pscriptfont: *mut windows::Win32::Globalization::SCRIPTFONTINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CodePageToScriptID(&self, uicodepage: u32) -> windows_core::Result<u8>;);
}

impl IMLangLineBreakConsole_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn BreakLineML(&self, psrcmlstr: windows_core::Ref<'_, IMLangString>, lsrcpos: i32, lsrclen: i32, cmincolumns: i32, cmaxcolumns: i32, pllinelen: *mut i32, plskiplen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BreakLineW(&self, locale: u32, pszsrc: &windows_core::PCWSTR, cchsrc: i32, cmaxcolumns: i32, pcchline: *mut i32, pcchskip: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BreakLineA(&self, locale: u32, ucodepage: u32, pszsrc: &windows_core::PCSTR, cchsrc: i32, cmaxcolumns: i32, pcchline: *mut i32, pcchskip: *mut i32) -> windows_core::Result<()>;);
}

impl IMLangString_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Sync(&self, fnoaccess: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLength(&self, pllen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMLStr(&self, ldestpos: i32, ldestlen: i32, psrcmlstr: windows_core::Ref<'_, windows_core::IUnknown>, lsrcpos: i32, lsrclen: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMLStr(&self, lsrcpos: i32, lsrclen: i32, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, dwclscontext: u32, piid: *const windows_core::GUID, ppdestmlstr: windows_core::OutRef<'_, windows_core::IUnknown>, pldestpos: *mut i32, pldestlen: *mut i32) -> windows_core::Result<()>;);
}

impl IMLangStringAStr_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetAStr(&self, ldestpos: i32, ldestlen: i32, ucodepage: u32, pszsrc: &windows_core::PCSTR, cchsrc: i32, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStrBufA(&self, ldestpos: i32, ldestlen: i32, ucodepage: u32, psrcbuf: windows_core::Ref<'_, IMLangStringBufA>, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAStr(&self, lsrcpos: i32, lsrclen: i32, ucodepagein: u32, pucodepageout: *const u32, pszdest: windows_core::PSTR, cchdest: i32, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStrBufA(&self, lsrcpos: i32, lsrcmaxlen: i32, pudestcodepage: *mut u32, ppdestbuf: windows_core::OutRef<'_, IMLangStringBufA>, pldestlen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockAStr(&self, lsrcpos: i32, lsrclen: i32, lflags: i32, ucodepagein: u32, cchrequest: i32, pucodepageout: *mut u32, ppszdest: *mut windows_core::PSTR, pcchdest: *mut i32, pldestlen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockAStr(&self, pszsrc: &windows_core::PCSTR, cchsrc: i32, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetLocale(&self, ldestpos: i32, ldestlen: i32, locale: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocale(&self, lsrcpos: i32, lsrcmaxlen: i32, plocale: *mut u32, pllocalepos: *mut i32, pllocalelen: *mut i32) -> windows_core::Result<()>;);
}

impl IMLangStringBufA_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetStatus(&self, plflags: *mut i32, pcchbuf: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockBuf(&self, cchoffset: i32, cchmaxlock: i32, ppszbuf: *mut *mut i8, pcchbuf: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockBuf(&self, pszbuf: &windows_core::PCSTR, cchoffset: i32, cchwrite: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Insert(&self, cchoffset: i32, cchmaxinsert: i32, pcchactual: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Delete(&self, cchoffset: i32, cchdelete: i32) -> windows_core::Result<()>;);
}

impl IMLangStringBufW_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetStatus(&self, plflags: *mut i32, pcchbuf: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockBuf(&self, cchoffset: i32, cchmaxlock: i32, ppszbuf: *mut *mut u16, pcchbuf: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockBuf(&self, pszbuf: &windows_core::PCWSTR, cchoffset: i32, cchwrite: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Insert(&self, cchoffset: i32, cchmaxinsert: i32, pcchactual: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Delete(&self, cchoffset: i32, cchdelete: i32) -> windows_core::Result<()>;);
}

impl IMLangStringWStr_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetWStr(&self, ldestpos: i32, ldestlen: i32, pszsrc: &windows_core::PCWSTR, cchsrc: i32, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStrBufW(&self, ldestpos: i32, ldestlen: i32, psrcbuf: windows_core::Ref<'_, windows::Win32::Globalization::IMLangStringBufW>, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetWStr(&self, lsrcpos: i32, lsrclen: i32, pszdest: windows_core::PWSTR, cchdest: i32, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStrBufW(&self, lsrcpos: i32, lsrcmaxlen: i32, ppdestbuf: windows_core::OutRef<'_, windows::Win32::Globalization::IMLangStringBufW>, pldestlen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockWStr(&self, lsrcpos: i32, lsrclen: i32, lflags: i32, cchrequest: i32, ppszdest: *mut windows_core::PWSTR, pcchdest: *mut i32, pldestlen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockWStr(&self, pszsrc: &windows_core::PCWSTR, cchsrc: i32, pcchactual: *mut i32, plactuallen: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetLocale(&self, ldestpos: i32, ldestlen: i32, locale: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocale(&self, lsrcpos: i32, lsrcmaxlen: i32, plocale: *mut u32, pllocalepos: *mut i32, pllocalelen: *mut i32) -> windows_core::Result<()>;);
}

impl IMultiLanguage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetNumberOfCodePageInfo(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetCodePageInfo(&self, uicodepage: u32, pcodepageinfo: *mut windows::Win32::Globalization::MIMECPINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFamilyCodePage(&self, uicodepage: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn EnumCodePages(&self, grfflags: u32) -> windows_core::Result<windows::Win32::Globalization::IEnumCodePage>;);
    impl_com_contract_result_method!(fn GetCharsetInfo(&self, charset: &windows_core::BSTR, pcharsetinfo: *mut windows::Win32::Globalization::MIMECSETINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsConvertible(&self, dwsrcencoding: u32, dwdstencoding: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertString(&self, pdwmode: *mut u32, dwsrcencoding: u32, dwdstencoding: u32, psrcstr: *const u8, pcsrcsize: *mut u32, pdststr: *mut u8, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringToUnicode(&self, pdwmode: *mut u32, dwencoding: u32, psrcstr: &windows_core::PCSTR, pcsrcsize: *mut u32, pdststr: windows_core::PWSTR, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringFromUnicode(&self, pdwmode: *mut u32, dwencoding: u32, psrcstr: &windows_core::PCWSTR, pcsrcsize: *mut u32, pdststr: windows_core::PSTR, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringReset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRfc1766FromLcid(&self, locale: u32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetLcidFromRfc1766(&self, plocale: *mut u32, bstrrfc1766: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumRfc1766(&self) -> windows_core::Result<windows::Win32::Globalization::IEnumRfc1766>;);
    impl_com_contract_result_method!(fn GetRfc1766Info(&self, locale: u32, prfc1766info: *mut windows::Win32::Globalization::RFC1766INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateConvertCharset(&self, uisrccodepage: u32, uidstcodepage: u32, dwproperty: u32) -> windows_core::Result<windows::Win32::Globalization::IMLangConvertCharset>;);
}

impl IMultiLanguage2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetNumberOfCodePageInfo(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetCodePageInfo(&self, uicodepage: u32, langid: u16, pcodepageinfo: *mut windows::Win32::Globalization::MIMECPINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFamilyCodePage(&self, uicodepage: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn EnumCodePages(&self, grfflags: u32, langid: u16) -> windows_core::Result<windows::Win32::Globalization::IEnumCodePage>;);
    impl_com_contract_result_method!(fn GetCharsetInfo(&self, charset: &windows_core::BSTR, pcharsetinfo: *mut windows::Win32::Globalization::MIMECSETINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsConvertible(&self, dwsrcencoding: u32, dwdstencoding: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertString(&self, pdwmode: *mut u32, dwsrcencoding: u32, dwdstencoding: u32, psrcstr: *const u8, pcsrcsize: *mut u32, pdststr: *mut u8, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringToUnicode(&self, pdwmode: *mut u32, dwencoding: u32, psrcstr: &windows_core::PCSTR, pcsrcsize: *mut u32, pdststr: windows_core::PWSTR, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringFromUnicode(&self, pdwmode: *mut u32, dwencoding: u32, psrcstr: &windows_core::PCWSTR, pcsrcsize: *mut u32, pdststr: windows_core::PSTR, pcdstsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringReset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRfc1766FromLcid(&self, locale: u32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetLcidFromRfc1766(&self, plocale: *mut u32, bstrrfc1766: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumRfc1766(&self, langid: u16) -> windows_core::Result<windows::Win32::Globalization::IEnumRfc1766>;);
    impl_com_contract_result_method!(fn GetRfc1766Info(&self, locale: u32, langid: u16, prfc1766info: *mut windows::Win32::Globalization::RFC1766INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateConvertCharset(&self, uisrccodepage: u32, uidstcodepage: u32, dwproperty: u32) -> windows_core::Result<windows::Win32::Globalization::IMLangConvertCharset>;);
    impl_com_contract_result_method!(fn ConvertStringInIStream(&self, pdwmode: *mut u32, dwflag: u32, lpfallback: &windows_core::PCWSTR, dwsrcencoding: u32, dwdstencoding: u32, pstmin: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, pstmout: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringToUnicodeEx(&self, pdwmode: *mut u32, dwencoding: u32, psrcstr: &windows_core::PCSTR, pcsrcsize: *mut u32, pdststr: windows_core::PWSTR, pcdstsize: *mut u32, dwflag: u32, lpfallback: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertStringFromUnicodeEx(&self, pdwmode: *mut u32, dwencoding: u32, psrcstr: &windows_core::PCWSTR, pcsrcsize: *mut u32, pdststr: windows_core::PSTR, pcdstsize: *mut u32, dwflag: u32, lpfallback: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DetectCodepageInIStream(&self, dwflag: u32, dwprefwincodepage: u32, pstmin: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, lpencoding: *mut windows::Win32::Globalization::DetectEncodingInfo, pnscores: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DetectInputCodepage(&self, dwflag: u32, dwprefwincodepage: u32, psrcstr: &windows_core::PCSTR, pcsrcsize: *mut i32, lpencoding: *mut windows::Win32::Globalization::DetectEncodingInfo, pnscores: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ValidateCodePage(&self, uicodepage: u32, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCodePageDescription(&self, uicodepage: u32, lcid: u32, lpwidecharstr: windows_core::PWSTR, cchwidechar: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsCodePageInstallable(&self, uicodepage: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMimeDBSource(&self, dwsource: windows::Win32::Globalization::MIMECONTF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNumberOfScripts(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn EnumScripts(&self, dwflags: u32, langid: u16) -> windows_core::Result<windows::Win32::Globalization::IEnumScript>;);
    impl_com_contract_result_method!(fn ValidateCodePageEx(&self, uicodepage: u32, hwnd: windows::Win32::Foundation::HWND, dwfiodcontrol: u32) -> windows_core::Result<()>;);
}

impl IMultiLanguage3_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn DetectOutboundCodePage(&self, dwflags: u32, lpwidecharstr: &windows_core::PCWSTR, cchwidechar: u32, puipreferredcodepages: *const u32, npreferredcodepages: u32, puidetectedcodepages: *mut u32, pndetectedcodepages: *mut u32, lpspecialchar: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DetectOutboundCodePageInIStream(&self, dwflags: u32, pstrin: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, puipreferredcodepages: *const u32, npreferredcodepages: u32, puidetectedcodepages: *mut u32, pndetectedcodepages: *mut u32, lpspecialchar: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IOptionDescription_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Heading(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Description(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Labels(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
}

impl ISpellCheckProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn LanguageTag(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Check(&self, text: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Globalization::IEnumSpellingError>;);
    impl_com_contract_result_method!(fn Suggest(&self, word: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
    impl_com_contract_result_method!(fn GetOptionValue(&self, optionid: &windows_core::PCWSTR) -> windows_core::Result<u8>;);
    impl_com_contract_result_method!(fn SetOptionValue(&self, optionid: &windows_core::PCWSTR, value: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OptionIds(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn LocalizedName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetOptionDescription(&self, optionid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Globalization::IOptionDescription>;);
    impl_com_contract_result_method!(fn InitializeWordlist(&self, wordlisttype: windows::Win32::Globalization::WORDLIST_TYPE, words: windows_core::Ref<'_, windows::Win32::System::Com::IEnumString>) -> windows_core::Result<()>;);
}

impl ISpellCheckProviderFactory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SupportedLanguages(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
    impl_com_contract_result_method!(fn IsSupported(&self, languagetag: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn CreateSpellCheckProvider(&self, languagetag: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Globalization::ISpellCheckProvider>;);
}

impl ISpellChecker_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn LanguageTag(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Check(&self, text: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Globalization::IEnumSpellingError>;);
    impl_com_contract_result_method!(fn Suggest(&self, word: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
    impl_com_contract_result_method!(fn Add(&self, word: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Ignore(&self, word: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AutoCorrect(&self, from: &windows_core::PCWSTR, to: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOptionValue(&self, optionid: &windows_core::PCWSTR) -> windows_core::Result<u8>;);
    impl_com_contract_result_method!(fn OptionIds(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn LocalizedName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn add_SpellCheckerChanged(&self, handler: windows_core::Ref<'_, ISpellCheckerChangedEventHandler>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn remove_SpellCheckerChanged(&self, eventcookie: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOptionDescription(&self, optionid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Globalization::IOptionDescription>;);
    impl_com_contract_result_method!(fn ComprehensiveCheck(&self, text: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Globalization::IEnumSpellingError>;);
}

impl ISpellChecker2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Remove(&self, word: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl ISpellCheckerChangedEventHandler_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Invoke(&self, sender: windows_core::Ref<'_, windows::Win32::Globalization::ISpellChecker>) -> windows_core::Result<()>;);
}

impl ISpellCheckerFactory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SupportedLanguages(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
    impl_com_contract_result_method!(fn IsSupported(&self, languagetag: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn CreateSpellChecker(&self, languagetag: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Globalization::ISpellChecker>;);
}

impl ISpellingError_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn StartIndex(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Length(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CorrectiveAction(&self) -> windows_core::Result<windows::Win32::Globalization::CORRECTIVE_ACTION>;);
    impl_com_contract_result_method!(fn Replacement(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IUserDictionariesRegistrar_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterUserDictionary(&self, dictionarypath: &windows_core::PCWSTR, languagetag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterUserDictionary(&self, dictionarypath: &windows_core::PCWSTR, languagetag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IABContainer_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateEntry(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, ulcreateflags: u32) -> windows_core::Result<IMAPIProp>;);
    impl_com_contract_result_method!(fn CopyEntries(&self, lpentries: *const windows::Win32::System::AddressBook::SBinaryArray, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteEntries(&self, lpentries: *const windows::Win32::System::AddressBook::SBinaryArray, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResolveNames(&self, lpproptagarray: *const windows::Win32::System::AddressBook::SPropTagArray, ulflags: u32, lpadrlist: *const windows::Win32::System::AddressBook::ADRLIST) -> windows_core::Result<windows::Win32::System::AddressBook::FlagList>;);
}

impl IMAPIContainer_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetContentsTable(&self, ulflags: u32) -> windows_core::Result<IMAPITable>;);
    impl_com_contract_result_method!(fn GetHierarchyTable(&self, ulflags: u32) -> windows_core::Result<IMAPITable>;);
    impl_com_contract_result_method!(fn OpenEntry(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, lpinterface: *mut windows_core::GUID, ulflags: u32, lpulobjtype: *mut u32, lppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSearchCriteria(&self, lprestriction: *const windows::Win32::System::AddressBook::SRestriction, lpcontainerlist: *const windows::Win32::System::AddressBook::SBinaryArray, ulsearchflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSearchCriteria(&self, ulflags: u32, lpprestriction: *mut *mut windows::Win32::System::AddressBook::SRestriction, lppcontainerlist: *mut *mut windows::Win32::System::AddressBook::SBinaryArray, lpulsearchstate: *mut u32) -> windows_core::Result<()>;);
}

impl IMAPIProp_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetLastError(&self, hresult: windows_core::HRESULT, ulflags: u32, lppmapierror: *mut *mut windows::Win32::System::AddressBook::MAPIERROR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveChanges(&self, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProps(&self, lpproptagarray: *mut windows::Win32::System::AddressBook::SPropTagArray, ulflags: u32, lpcvalues: *mut u32, lppproparray: *mut *mut windows::Win32::System::AddressBook::SPropValue) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropList(&self, ulflags: u32, lppproptagarray: *mut *mut windows::Win32::System::AddressBook::SPropTagArray) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenProperty(&self, ulproptag: u32, lpiid: *mut windows_core::GUID, ulinterfaceoptions: u32, ulflags: u32, lppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProps(&self, cvalues: u32, lpproparray: *mut windows::Win32::System::AddressBook::SPropValue, lppproblems: *mut *mut windows::Win32::System::AddressBook::SPropProblemArray) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteProps(&self, lpproptagarray: *mut windows::Win32::System::AddressBook::SPropTagArray, lppproblems: *mut *mut windows::Win32::System::AddressBook::SPropProblemArray) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyTo(&self, ciidexclude: u32, rgiidexclude: *mut windows_core::GUID, lpexcludeprops: *mut windows::Win32::System::AddressBook::SPropTagArray, uluiparam: usize, lpprogress: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMAPIProgress>, lpinterface: *mut windows_core::GUID, lpdestobj: *mut core::ffi::c_void, ulflags: u32, lppproblems: *mut *mut windows::Win32::System::AddressBook::SPropProblemArray) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyProps(&self, lpincludeprops: *mut windows::Win32::System::AddressBook::SPropTagArray, uluiparam: usize, lpprogress: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMAPIProgress>, lpinterface: *mut windows_core::GUID, lpdestobj: *mut core::ffi::c_void, ulflags: u32, lppproblems: *mut *mut windows::Win32::System::AddressBook::SPropProblemArray) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNamesFromIDs(&self, lppproptags: *mut *mut windows::Win32::System::AddressBook::SPropTagArray, lppropsetguid: *mut windows_core::GUID, ulflags: u32, lpcpropnames: *mut u32, lppppropnames: *mut *mut *mut windows::Win32::System::AddressBook::MAPINAMEID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIDsFromNames(&self, cpropnames: u32, lpppropnames: *mut *mut windows::Win32::System::AddressBook::MAPINAMEID, ulflags: u32, lppproptags: *mut *mut windows::Win32::System::AddressBook::SPropTagArray) -> windows_core::Result<()>;);
}

impl IAddrBook_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OpenEntry(&self, cbentryid: u32, lpentryid: *mut windows::Win32::System::AddressBook::ENTRYID, lpinterface: *mut windows_core::GUID, ulflags: u32, lpulobjtype: *mut u32, lppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CompareEntryIDs(&self, cbentryid1: u32, lpentryid1: *mut windows::Win32::System::AddressBook::ENTRYID, cbentryid2: u32, lpentryid2: *mut windows::Win32::System::AddressBook::ENTRYID, ulflags: u32, lpulresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Advise(&self, cbentryid: u32, lpentryid: *mut windows::Win32::System::AddressBook::ENTRYID, uleventmask: u32, lpadvisesink: windows_core::Ref<'_, IMAPIAdviseSink>, lpulconnection: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unadvise(&self, ulconnection: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateOneOff(&self, lpszname: *mut i8, lpszadrtype: *mut i8, lpszaddress: *mut i8, ulflags: u32, lpcbentryid: *mut u32, lppentryid: *mut *mut windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NewEntry(&self, uluiparam: u32, ulflags: u32, cbeidcontainer: u32, lpeidcontainer: *mut windows::Win32::System::AddressBook::ENTRYID, cbeidnewentrytpl: u32, lpeidnewentrytpl: *mut windows::Win32::System::AddressBook::ENTRYID, lpcbeidnewentry: *mut u32, lppeidnewentry: *mut *mut windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResolveName(&self, uluiparam: usize, ulflags: u32, lpsznewentrytitle: *mut i8, lpadrlist: *mut windows::Win32::System::AddressBook::ADRLIST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Address(&self, lpuluiparam: *mut u32, lpadrparms: *mut windows::Win32::System::AddressBook::ADRPARM, lppadrlist: *mut *mut windows::Win32::System::AddressBook::ADRLIST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Details(&self, lpuluiparam: *mut usize, lpfndismiss: windows::Win32::System::AddressBook::LPFNDISMISS, lpvdismisscontext: *mut core::ffi::c_void, cbentryid: u32, lpentryid: *mut windows::Win32::System::AddressBook::ENTRYID, lpfbuttoncallback: windows::Win32::System::AddressBook::LPFNBUTTON, lpvbuttoncontext: *mut core::ffi::c_void, lpszbuttontext: *mut i8, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RecipOptions(&self, uluiparam: u32, ulflags: u32, lprecip: *mut windows::Win32::System::AddressBook::ADRENTRY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryDefaultRecipOpt(&self, lpszadrtype: *mut i8, ulflags: u32, lpcvalues: *mut u32, lppoptions: *mut *mut windows::Win32::System::AddressBook::SPropValue) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPAB(&self, lpcbentryid: *mut u32, lppentryid: *mut *mut windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPAB(&self, cbentryid: u32, lpentryid: *mut windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultDir(&self, lpcbentryid: *mut u32, lppentryid: *mut *mut windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDefaultDir(&self, cbentryid: u32, lpentryid: *mut windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSearchPath(&self, ulflags: u32, lppsearchpath: *mut *mut windows::Win32::System::AddressBook::SRowSet) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSearchPath(&self, ulflags: u32, lpsearchpath: *mut windows::Win32::System::AddressBook::SRowSet) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PrepareRecips(&self, ulflags: u32, lpproptagarray: *mut windows::Win32::System::AddressBook::SPropTagArray, lpreciplist: *mut windows::Win32::System::AddressBook::ADRLIST) -> windows_core::Result<()>;);
}

impl IDistList_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateEntry(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, ulcreateflags: u32) -> windows_core::Result<IMAPIProp>;);
    impl_com_contract_result_method!(fn CopyEntries(&self, lpentries: *const windows::Win32::System::AddressBook::SBinaryArray, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteEntries(&self, lpentries: *const windows::Win32::System::AddressBook::SBinaryArray, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResolveNames(&self, lpproptagarray: *const windows::Win32::System::AddressBook::SPropTagArray, ulflags: u32, lpadrlist: *const windows::Win32::System::AddressBook::ADRLIST) -> windows_core::Result<windows::Win32::System::AddressBook::FlagList>;);
}

impl IMAPIAdviseSink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn OnNotify(&self, cnotif: u32, lpnotifications: *mut windows::Win32::System::AddressBook::NOTIFICATION) -> u32;);
}

impl IMAPIControl_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetLastError(&self, hresult: windows_core::HRESULT, ulflags: u32) -> windows_core::Result<*mut windows::Win32::System::AddressBook::MAPIERROR>;);
    impl_com_contract_result_method!(fn Activate(&self, ulflags: u32, uluiparam: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetState(&self, ulflags: u32, lpulstate: *mut u32) -> windows_core::Result<()>;);
}

impl IMAPIFolder_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateMessage(&self, lpinterface: *mut windows_core::GUID, ulflags: u32, lppmessage: windows_core::OutRef<'_, IMessage>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyMessages(&self, lpmsglist: *const windows::Win32::System::AddressBook::SBinaryArray, lpinterface: *const windows_core::GUID, lpdestfolder: *const core::ffi::c_void, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteMessages(&self, lpmsglist: *const windows::Win32::System::AddressBook::SBinaryArray, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateFolder(&self, ulfoldertype: u32, lpszfoldername: *const i8, lpszfoldercomment: *const i8, lpinterface: *const windows_core::GUID, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IMAPIFolder>;);
    impl_com_contract_result_method!(fn CopyFolder(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, lpinterface: *const windows_core::GUID, lpdestfolder: *const core::ffi::c_void, lpsznewfoldername: *const i8, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteFolder(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetReadFlags(&self, lpmsglist: *const windows::Win32::System::AddressBook::SBinaryArray, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMessageStatus(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, ulflags: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetMessageStatus(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, ulnewstatus: u32, ulnewstatusmask: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SaveContentsSort(&self, lpsortcriteria: *const windows::Win32::System::AddressBook::SSortOrderSet, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EmptyFolder(&self, uluiparam: usize, lpprogress: windows_core::Ref<'_, IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
}

impl IMAPIProgress_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Progress(&self, ulvalue: u32, ulcount: u32, ultotal: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFlags(&self, lpulflags: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMax(&self, lpulmax: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMin(&self, lpulmin: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetLimits(&self, lpulmin: *mut u32, lpulmax: *mut u32, lpulflags: *mut u32) -> windows_core::Result<()>;);
}

impl IMAPIStatus_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ValidateState(&self, uluiparam: usize, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SettingsDialog(&self, uluiparam: usize, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ChangePassword(&self, lpoldpass: *const i8, lpnewpass: *const i8, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FlushQueues(&self, uluiparam: usize, cbtargettransport: u32, lptargettransport: *const windows::Win32::System::AddressBook::ENTRYID, ulflags: u32) -> windows_core::Result<()>;);
}

impl IMAPITable_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetLastError(&self, hresult: windows_core::HRESULT, ulflags: u32, lppmapierror: *mut *mut windows::Win32::System::AddressBook::MAPIERROR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Advise(&self, uleventmask: u32, lpadvisesink: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMAPIAdviseSink>, lpulconnection: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unadvise(&self, ulconnection: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStatus(&self, lpultablestatus: *mut u32, lpultabletype: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetColumns(&self, lpproptagarray: *mut windows::Win32::System::AddressBook::SPropTagArray, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryColumns(&self, ulflags: u32, lpproptagarray: *mut *mut windows::Win32::System::AddressBook::SPropTagArray) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRowCount(&self, ulflags: u32, lpulcount: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SeekRow(&self, bkorigin: u32, lrowcount: i32, lplrowssought: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SeekRowApprox(&self, ulnumerator: u32, uldenominator: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryPosition(&self, lpulrow: *mut u32, lpulnumerator: *mut u32, lpuldenominator: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindRow(&self, lprestriction: *mut windows::Win32::System::AddressBook::SRestriction, bkorigin: u32, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Restrict(&self, lprestriction: *mut windows::Win32::System::AddressBook::SRestriction, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateBookmark(&self, lpbkposition: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FreeBookmark(&self, bkposition: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SortTable(&self, lpsortcriteria: *mut windows::Win32::System::AddressBook::SSortOrderSet, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QuerySortOrder(&self, lppsortcriteria: *mut *mut windows::Win32::System::AddressBook::SSortOrderSet) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryRows(&self, lrowcount: i32, ulflags: u32, lpprows: *mut *mut windows::Win32::System::AddressBook::SRowSet) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Abort(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExpandRow(&self, cbinstancekey: u32, pbinstancekey: *mut u8, ulrowcount: u32, ulflags: u32, lpprows: *mut *mut windows::Win32::System::AddressBook::SRowSet, lpulmorerows: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CollapseRow(&self, cbinstancekey: u32, pbinstancekey: *mut u8, ulflags: u32, lpulrowcount: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WaitForCompletion(&self, ulflags: u32, ultimeout: u32, lpultablestatus: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCollapseState(&self, ulflags: u32, cbinstancekey: u32, lpbinstancekey: *mut u8, lpcbcollapsestate: *mut u32, lppbcollapsestate: *mut *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCollapseState(&self, ulflags: u32, cbcollapsestate: u32, pbcollapsestate: *mut u8, lpbklocation: *mut u32) -> windows_core::Result<()>;);
}

impl IMessage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetAttachmentTable(&self, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IMAPITable>;);
    impl_com_contract_result_method!(fn OpenAttach(&self, ulattachmentnum: u32, lpinterface: *const windows_core::GUID, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IAttach>;);
    impl_com_contract_result_method!(fn CreateAttach(&self, lpinterface: *const windows_core::GUID, ulflags: u32, lpulattachmentnum: *mut u32, lppattach: windows_core::OutRef<'_, windows::Win32::System::AddressBook::IAttach>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteAttach(&self, ulattachmentnum: u32, uluiparam: usize, lpprogress: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMAPIProgress>, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRecipientTable(&self, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IMAPITable>;);
    impl_com_contract_result_method!(fn ModifyRecipients(&self, ulflags: u32, lpmods: *const windows::Win32::System::AddressBook::ADRLIST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SubmitMessage(&self, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetReadFlag(&self, ulflags: u32) -> windows_core::Result<()>;);
}

impl IMsgStore_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Advise(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, uleventmask: u32, lpadvisesink: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMAPIAdviseSink>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Unadvise(&self, ulconnection: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CompareEntryIDs(&self, cbentryid1: u32, lpentryid1: *const windows::Win32::System::AddressBook::ENTRYID, cbentryid2: u32, lpentryid2: *const windows::Win32::System::AddressBook::ENTRYID, ulflags: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn OpenEntry(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, lpinterface: *const windows_core::GUID, ulflags: u32, lpulobjtype: *mut u32, ppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetReceiveFolder(&self, lpszmessageclass: *const i8, ulflags: u32, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetReceiveFolder(&self, lpszmessageclass: *const i8, ulflags: u32, lpcbentryid: *mut u32, lppentryid: *mut *mut windows::Win32::System::AddressBook::ENTRYID, lppszexplicitclass: *mut *mut i8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetReceiveFolderTable(&self, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IMAPITable>;);
    impl_com_contract_result_method!(fn StoreLogoff(&self, lpulflags: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AbortSubmit(&self, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutgoingQueue(&self, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IMAPITable>;);
    impl_com_contract_result_method!(fn SetLockState(&self, lpmessage: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMessage>, ullockstate: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FinishedMsg(&self, ulflags: u32, cbentryid: u32, lpentryid: *const windows::Win32::System::AddressBook::ENTRYID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NotifyNewMail(&self, lpnotification: *const windows::Win32::System::AddressBook::NOTIFICATION) -> windows_core::Result<()>;);
}

impl IPropData_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn HrSetObjAccess(&self, ulaccess: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrSetPropAccess(&self, lpproptagarray: *mut windows::Win32::System::AddressBook::SPropTagArray, rgulaccess: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrGetPropAccess(&self, lppproptagarray: *mut *mut windows::Win32::System::AddressBook::SPropTagArray, lprgulaccess: *mut *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrAddObjProps(&self, lppproptagarray: *mut windows::Win32::System::AddressBook::SPropTagArray, lprgulaccess: *mut *mut windows::Win32::System::AddressBook::SPropProblemArray) -> windows_core::Result<()>;);
}

impl IProviderAdmin_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetLastError(&self, hresult: windows_core::HRESULT, ulflags: u32) -> windows_core::Result<*mut windows::Win32::System::AddressBook::MAPIERROR>;);
    impl_com_contract_result_method!(fn GetProviderTable(&self, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IMAPITable>;);
    impl_com_contract_result_method!(fn CreateProvider(&self, lpszprovider: *const i8, cvalues: u32, lpprops: *const windows::Win32::System::AddressBook::SPropValue, uluiparam: usize, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::MAPIUID>;);
    impl_com_contract_result_method!(fn DeleteProvider(&self, lpuid: *const windows::Win32::System::AddressBook::MAPIUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenProfileSection(&self, lpuid: *const windows::Win32::System::AddressBook::MAPIUID, lpinterface: *const windows_core::GUID, ulflags: u32) -> windows_core::Result<windows::Win32::System::AddressBook::IProfSect>;);
}

impl ITableData_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn HrGetView(&self, lpssortorderset: *mut windows::Win32::System::AddressBook::SSortOrderSet, lpfcallerrelease: *mut windows::Win32::System::AddressBook::CALLERRELEASE, ulcallerdata: u32, lppmapitable: windows_core::OutRef<'_, windows::Win32::System::AddressBook::IMAPITable>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrModifyRow(&self, param0: *mut windows::Win32::System::AddressBook::SRow) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrDeleteRow(&self, lpspropvalue: *mut windows::Win32::System::AddressBook::SPropValue) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrQueryRow(&self, lpspropvalue: *mut windows::Win32::System::AddressBook::SPropValue, lppsrow: *mut *mut windows::Win32::System::AddressBook::SRow, lpulirow: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrEnumRow(&self, ulrownumber: u32, lppsrow: *mut *mut windows::Win32::System::AddressBook::SRow) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrNotify(&self, ulflags: u32, cvalues: u32, lpspropvalue: *mut windows::Win32::System::AddressBook::SPropValue) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrInsertRow(&self, ulirow: u32, lpsrow: *mut windows::Win32::System::AddressBook::SRow) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrModifyRows(&self, ulflags: u32, lpsrowset: *mut windows::Win32::System::AddressBook::SRowSet) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrDeleteRows(&self, ulflags: u32, lprowsettodelete: *mut windows::Win32::System::AddressBook::SRowSet, crowsdeleted: *mut u32) -> windows_core::Result<()>;);
}

impl IWABExtInit_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, lpwabextdisplay: *mut windows::Win32::System::AddressBook::WABEXTDISPLAY) -> windows_core::Result<()>;);
}

impl IWABObject_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetLastError(&self, hresult: windows_core::HRESULT, ulflags: u32, lppmapierror: *mut *mut windows::Win32::System::AddressBook::MAPIERROR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AllocateBuffer(&self, cbsize: u32, lppbuffer: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AllocateMore(&self, cbsize: u32, lpobject: *const core::ffi::c_void, lppbuffer: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FreeBuffer(&self, lpbuffer: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Backup(&self, lpfilename: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Import(&self, lpwip: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Find(&self, lpiab: windows_core::Ref<'_, windows::Win32::System::AddressBook::IAddrBook>, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn VCardDisplay(&self, lpiab: windows_core::Ref<'_, windows::Win32::System::AddressBook::IAddrBook>, hwnd: windows::Win32::Foundation::HWND, lpszfilename: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LDAPUrl(&self, lpiab: windows_core::Ref<'_, windows::Win32::System::AddressBook::IAddrBook>, hwnd: windows::Win32::Foundation::HWND, ulflags: u32, lpszurl: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::System::AddressBook::IMailUser>;);
    impl_com_contract_result_method!(fn VCardCreate(&self, lpiab: windows_core::Ref<'_, windows::Win32::System::AddressBook::IAddrBook>, ulflags: u32, lpszvcard: &windows_core::PCSTR, lpmailuser: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMailUser>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn VCardRetrieve(&self, lpiab: windows_core::Ref<'_, windows::Win32::System::AddressBook::IAddrBook>, ulflags: u32, lpszvcard: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::System::AddressBook::IMailUser>;);
    impl_com_contract_result_method!(fn GetMe(&self, lpiab: windows_core::Ref<'_, windows::Win32::System::AddressBook::IAddrBook>, ulflags: u32, lpdwaction: *mut u32, lpsbeid: *mut windows::Win32::System::AddressBook::SBinary, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMe(&self, lpiab: windows_core::Ref<'_, windows::Win32::System::AddressBook::IAddrBook>, ulflags: u32, sbeid: &windows::Win32::System::AddressBook::SBinary, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
}

impl IWdsTransportCacheable_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Dirty(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Discard(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Refresh(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Commit(&self) -> windows_core::Result<()>;);
}

impl IWdsTransportClient_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Session(&self) -> windows_core::Result<IWdsTransportSession>;);
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn MacAddress(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn IpAddress(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn PercentCompletion(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn JoinDuration(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CpuUtilization(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn MemoryUtilization(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn NetworkUtilization(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn UserIdentity(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Disconnect(&self, disconnectiontype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_DISCONNECT_TYPE) -> windows_core::Result<()>;);
}

impl IWdsTransportCollection_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn get_Item(&self, ulindex: u32) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
}

impl IWdsTransportConfigurationManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ServicePolicy(&self) -> windows_core::Result<IWdsTransportServicePolicy>;);
    impl_com_contract_result_method!(fn DiagnosticsPolicy(&self) -> windows_core::Result<IWdsTransportDiagnosticsPolicy>;);
    impl_com_contract_result_method!(fn get_WdsTransportServicesRunning(&self, brealtimestatus: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn EnableWdsTransportServices(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisableWdsTransportServices(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartWdsTransportServices(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StopWdsTransportServices(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RestartWdsTransportServices(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NotifyWdsTransportServices(&self, servicenotification: windows::Win32::System::DeploymentServices::WDSTRANSPORT_SERVICE_NOTIFICATION) -> windows_core::Result<()>;);
}

impl IWdsTransportConfigurationManager2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn MulticastSessionPolicy(&self) -> windows_core::Result<IWdsTransportMulticastSessionPolicy>;);
}

impl IWdsTransportContent_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Namespace(&self) -> windows_core::Result<IWdsTransportNamespace>;);
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn RetrieveSessions(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportCollection>;);
    impl_com_contract_result_method!(fn Terminate(&self) -> windows_core::Result<()>;);
}

impl IWdsTransportContentProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Description(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn FilePath(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn InitializationRoutine(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IWdsTransportDiagnosticsPolicy_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetEnabled(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Components(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetComponents(&self, ulcomponents: u32) -> windows_core::Result<()>;);
}

impl IWdsTransportManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetWdsTransportServer(&self, bszservername: &windows_core::BSTR) -> windows_core::Result<IWdsTransportServer>;);
}

impl IWdsTransportMulticastSessionPolicy_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SlowClientHandling(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::WDSTRANSPORT_SLOW_CLIENT_HANDLING_TYPE>;);
    impl_com_contract_result_method!(fn SetSlowClientHandling(&self, slowclienthandling: windows::Win32::System::DeploymentServices::WDSTRANSPORT_SLOW_CLIENT_HANDLING_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AutoDisconnectThreshold(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetAutoDisconnectThreshold(&self, ulthreshold: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MultistreamStreamCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetMultistreamStreamCount(&self, ulstreamcount: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SlowClientFallback(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetSlowClientFallback(&self, bclientfallback: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
}

impl IWdsTransportNamespace_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Type(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::WDSTRANSPORT_NAMESPACE_TYPE>;);
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetName(&self, bszname: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetFriendlyName(&self, bszfriendlyname: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Description(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetDescription(&self, bszdescription: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ContentProvider(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetContentProvider(&self, bszcontentprovider: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Configuration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetConfiguration(&self, bszconfiguration: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Registered(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Tombstoned(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn TombstoneTime(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn TransmissionStarted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Register(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Deregister(&self, bterminatesessions: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportNamespace>;);
    impl_com_contract_result_method!(fn Refresh(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RetrieveContents(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportCollection>;);
}

impl IWdsTransportNamespaceManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateNamespace(&self, namespacetype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_NAMESPACE_TYPE, bsznamespacename: &windows_core::BSTR, bszcontentprovider: &windows_core::BSTR, bszconfiguration: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportNamespace>;);
    impl_com_contract_result_method!(fn RetrieveNamespace(&self, bsznamespacename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportNamespace>;);
    impl_com_contract_result_method!(fn RetrieveNamespaces(&self, bszcontentprovider: &windows_core::BSTR, bsznamespacename: &windows_core::BSTR, bincludetombstones: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportCollection>;);
}

impl IWdsTransportNamespaceScheduledCast_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn StartTransmission(&self) -> windows_core::Result<()>;);
}

impl IWdsTransportNamespaceScheduledCastAutoStart_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn MinimumClients(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetMinimumClients(&self, ulminimumclients: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartTime(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn SetStartTime(&self, starttime: f64) -> windows_core::Result<()>;);
}

impl IWdsTransportServer_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetupManager(&self) -> windows_core::Result<IWdsTransportSetupManager>;);
    impl_com_contract_result_method!(fn ConfigurationManager(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportConfigurationManager>;);
    impl_com_contract_result_method!(fn NamespaceManager(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportNamespaceManager>;);
    impl_com_contract_result_method!(fn DisconnectClient(&self, ulclientid: u32, disconnectiontype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_DISCONNECT_TYPE) -> windows_core::Result<()>;);
}

impl IWdsTransportServer2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn TftpManager(&self) -> windows_core::Result<IWdsTransportTftpManager>;);
}

impl IWdsTransportServicePolicy_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn get_IpAddressSource(&self, addresstype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_TYPE) -> windows_core::Result<windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_SOURCE_TYPE>;);
    impl_com_contract_result_method!(fn put_IpAddressSource(&self, addresstype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_TYPE, sourcetype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_SOURCE_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn get_StartIpAddress(&self, addresstype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_TYPE) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn put_StartIpAddress(&self, addresstype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_TYPE, bszstartipaddress: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn get_EndIpAddress(&self, addresstype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_TYPE) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn put_EndIpAddress(&self, addresstype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_IP_ADDRESS_TYPE, bszendipaddress: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartPort(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetStartPort(&self, ulstartport: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndPort(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetEndPort(&self, ulendport: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NetworkProfile(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::WDSTRANSPORT_NETWORK_PROFILE_TYPE>;);
    impl_com_contract_result_method!(fn SetNetworkProfile(&self, profiletype: windows::Win32::System::DeploymentServices::WDSTRANSPORT_NETWORK_PROFILE_TYPE) -> windows_core::Result<()>;);
}

impl IWdsTransportServicePolicy2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn UdpPortPolicy(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::WDSTRANSPORT_UDP_PORT_POLICY>;);
    impl_com_contract_result_method!(fn SetUdpPortPolicy(&self, udpportpolicy: windows::Win32::System::DeploymentServices::WDSTRANSPORT_UDP_PORT_POLICY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TftpMaximumBlockSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetTftpMaximumBlockSize(&self, ultftpmaximumblocksize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnableTftpVariableWindowExtension(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetEnableTftpVariableWindowExtension(&self, benabletftpvariablewindowextension: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
}

impl IWdsTransportSession_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Content(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportContent>;);
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn NetworkInterfaceName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn NetworkInterfaceAddress(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn TransferRate(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn MasterClientId(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn RetrieveClients(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportCollection>;);
    impl_com_contract_result_method!(fn Terminate(&self) -> windows_core::Result<()>;);
}

impl IWdsTransportSetupManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Version(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn InstalledFeatures(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Protocols(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn RegisterContentProvider(&self, bszname: &windows_core::BSTR, bszdescription: &windows_core::BSTR, bszfilepath: &windows_core::BSTR, bszinitializationroutine: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeregisterContentProvider(&self, bszname: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IWdsTransportSetupManager2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn TftpCapabilities(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn ContentProviders(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportCollection>;);
}

impl IWdsTransportTftpClient_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn FileName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn IpAddress(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Timeout(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CurrentFileOffset(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn FileSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn BlockSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn WindowSize(&self) -> windows_core::Result<u32>;);
}

impl IWdsTransportTftpManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn RetrieveTftpClients(&self) -> windows_core::Result<windows::Win32::System::DeploymentServices::IWdsTransportCollection>;);
}

impl IBindCallbackRedirect_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Redirect(&self, lpcurl: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IBindHttpSecurity_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetIgnoreCertMask(&self) -> windows_core::Result<u32>;);
}

impl IBindProtocol_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateBinding(&self, szurl: &windows_core::PCWSTR, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<windows::Win32::System::Com::IBinding>;);
}

impl ICatalogFileInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCatalogFile(&self) -> windows_core::Result<windows_core::PSTR>;);
    impl_com_contract_result_method!(fn GetJavaTrust(&self, ppjavatrust: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ICodeInstall_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnCodeInstallProblem(&self, ulstatuscode: u32, szdestination: &windows_core::PCWSTR, szsource: &windows_core::PCWSTR, dwreserved: u32) -> windows_core::Result<()>;);
}

impl IWindowForBindingUI_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetWindow(&self, rguidreason: *const windows_core::GUID) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
}

impl IDataFilter_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn DoEncode(&self, dwflags: u32, linbuffersize: i32, pbinbuffer: *const u8, loutbuffersize: i32, pboutbuffer: *mut u8, linbytesavailable: i32, plinbytesread: *mut i32, ploutbyteswritten: *mut i32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DoDecode(&self, dwflags: u32, linbuffersize: i32, pbinbuffer: *const u8, loutbuffersize: i32, pboutbuffer: *mut u8, linbytesavailable: i32, plinbytesread: *mut i32, ploutbyteswritten: *mut i32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEncodingLevel(&self, dwenclevel: u32) -> windows_core::Result<()>;);
}

impl IEncodingFilterFactory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn FindBestFilter(&self, pwzcodein: &windows_core::PCWSTR, pwzcodeout: &windows_core::PCWSTR, info: &windows::Win32::System::Com::Urlmon::DATAINFO) -> windows_core::Result<windows::Win32::System::Com::Urlmon::IDataFilter>;);
    impl_com_contract_result_method!(fn GetDefaultFilter(&self, pwzcodein: &windows_core::PCWSTR, pwzcodeout: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Com::Urlmon::IDataFilter>;);
}

impl IGetBindHandle_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetBindHandle(&self, enumrequestedhandle: windows::Win32::System::Com::Urlmon::BINDHANDLETYPES) -> windows_core::Result<windows::Win32::Foundation::HANDLE>;);
}

impl IHttpNegotiate_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn BeginningTransaction(&self, szurl: &windows_core::PCWSTR, szheaders: &windows_core::PCWSTR, dwreserved: u32) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn OnResponse(&self, dwresponsecode: u32, szresponseheaders: &windows_core::PCWSTR, szrequestheaders: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IHttpNegotiate2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetRootSecurityId(&self, pbsecurityid: *mut u8, pcbsecurityid: *mut u32, dwreserved: usize) -> windows_core::Result<()>;);
}

impl IHttpNegotiate3_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetSerializedClientCertContext(&self, ppbcert: *mut *mut u8, pcbcert: *mut u32) -> windows_core::Result<()>;);
}

impl IHttpSecurity_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnSecurityProblem(&self, dwproblem: u32) -> windows_core::Result<()>;);
}

impl IInternetBindInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetBindInfo(&self, grfbindf: *mut u32, pbindinfo: *mut windows::Win32::System::Com::BINDINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBindString(&self, ulstringtype: u32, ppwzstr: *mut windows_core::PWSTR, cel: u32, pcelfetched: *mut u32) -> windows_core::Result<()>;);
}

impl IInternetBindInfoEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetBindInfoEx(&self, grfbindf: *mut u32, pbindinfo: *mut windows::Win32::System::Com::BINDINFO, grfbindf2: *mut u32, pdwreserved: *mut u32) -> windows_core::Result<()>;);
}

impl IInternetHostSecurityManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetSecurityId(&self, pbsecurityid: *mut u8, pcbsecurityid: *mut u32, dwreserved: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessUrlAction(&self, dwaction: u32, ppolicy: *mut u8, cbpolicy: u32, pcontext: *const u8, cbcontext: u32, dwflags: u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryCustomPolicy(&self, guidkey: *const windows_core::GUID, pppolicy: *mut *mut u8, pcbpolicy: *mut u32, pcontext: *const u8, cbcontext: u32, dwreserved: u32) -> windows_core::Result<()>;);
}

impl IInternetPriority_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetPriority(&self, npriority: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPriority(&self) -> windows_core::Result<i32>;);
}

impl IInternetProtocol_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Read(&self, pv: *mut core::ffi::c_void, cb: u32, pcbread: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Seek(&self, dlibmove: i64, dworigin: u32) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn LockRequest(&self, dwoptions: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockRequest(&self) -> windows_core::Result<()>;);
}

impl IInternetProtocolRoot_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Start(&self, szurl: &windows_core::PCWSTR, poiprotsink: windows_core::Ref<'_, IInternetProtocolSink>, poibindinfo: windows_core::Ref<'_, windows::Win32::System::Com::Urlmon::IInternetBindInfo>, grfpi: u32, dwreserved: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Continue(&self, pprotocoldata: *const windows::Win32::System::Com::Urlmon::PROTOCOLDATA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Abort(&self, hrreason: windows_core::HRESULT, dwoptions: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Terminate(&self, dwoptions: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Suspend(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Resume(&self) -> windows_core::Result<()>;);
}

impl IInternetProtocolEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn StartEx(&self, puri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>, poiprotsink: windows_core::Ref<'_, IInternetProtocolSink>, poibindinfo: windows_core::Ref<'_, windows::Win32::System::Com::Urlmon::IInternetBindInfo>, grfpi: u32, dwreserved: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()>;);
}

impl IInternetProtocolInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ParseUrl(&self, pwzurl: &windows_core::PCWSTR, parseaction: windows::Win32::System::Com::Urlmon::PARSEACTION, dwparseflags: u32, pwzresult: windows_core::PWSTR, cchresult: u32, pcchresult: *mut u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CombineUrl(&self, pwzbaseurl: &windows_core::PCWSTR, pwzrelativeurl: &windows_core::PCWSTR, dwcombineflags: u32, pwzresult: &windows_core::PCWSTR, cchresult: u32, pcchresult: *mut u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CompareUrl(&self, pwzurl1: &windows_core::PCWSTR, pwzurl2: &windows_core::PCWSTR, dwcompareflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryInfo(&self, pwzurl: &windows_core::PCWSTR, oueryoption: windows::Win32::System::Com::Urlmon::QUERYOPTION, dwqueryflags: u32, pbuffer: *mut core::ffi::c_void, cbbuffer: u32, pcbbuf: *mut u32, dwreserved: u32) -> windows_core::Result<()>;);
}

impl IInternetProtocolSink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Switch(&self, pprotocoldata: *const windows::Win32::System::Com::Urlmon::PROTOCOLDATA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReportProgress(&self, ulstatuscode: u32, szstatustext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReportData(&self, grfbscf: u32, ulprogress: u32, ulprogressmax: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReportResult(&self, hrresult: windows_core::HRESULT, dwerror: u32, szresult: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IInternetProtocolSinkStackable_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SwitchSink(&self, poiprotsink: windows_core::Ref<'_, windows::Win32::System::Com::Urlmon::IInternetProtocolSink>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CommitSwitch(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RollbackSwitch(&self) -> windows_core::Result<()>;);
}

impl IInternetSecurityManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetSecuritySite(&self, psite: windows_core::Ref<'_, IInternetSecurityMgrSite>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSecuritySite(&self) -> windows_core::Result<IInternetSecurityMgrSite>;);
    impl_com_contract_result_method!(fn MapUrlToZone(&self, pwszurl: &windows_core::PCWSTR, pdwzone: *mut u32, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSecurityId(&self, pwszurl: &windows_core::PCWSTR, pbsecurityid: *mut u8, pcbsecurityid: *mut u32, dwreserved: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessUrlAction(&self, pwszurl: &windows_core::PCWSTR, dwaction: u32, ppolicy: *mut u8, cbpolicy: u32, pcontext: *const u8, cbcontext: u32, dwflags: u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryCustomPolicy(&self, pwszurl: &windows_core::PCWSTR, guidkey: *const windows_core::GUID, pppolicy: *mut *mut u8, pcbpolicy: *mut u32, pcontext: *const u8, cbcontext: u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetZoneMapping(&self, dwzone: u32, lpszpattern: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetZoneMappings(&self, dwzone: u32, ppenumstring: windows_core::OutRef<'_, windows::Win32::System::Com::IEnumString>, dwflags: u32) -> windows_core::Result<()>;);
}

impl IInternetSecurityManagerEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ProcessUrlActionEx(&self, pwszurl: &windows_core::PCWSTR, dwaction: u32, ppolicy: *mut u8, cbpolicy: u32, pcontext: *const u8, cbcontext: u32, dwflags: u32, dwreserved: u32, pdwoutflags: *mut u32) -> windows_core::Result<()>;);
}

impl IInternetSecurityManagerEx2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn MapUrlToZoneEx2(&self, puri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>, pdwzone: *mut u32, dwflags: u32, ppwszmappedurl: *mut windows_core::PWSTR, pdwoutflags: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessUrlActionEx2(&self, puri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>, dwaction: u32, ppolicy: *mut u8, cbpolicy: u32, pcontext: *const u8, cbcontext: u32, dwflags: u32, dwreserved: usize, pdwoutflags: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSecurityIdEx2(&self, puri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>, pbsecurityid: *mut u8, pcbsecurityid: *mut u32, dwreserved: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryCustomPolicyEx2(&self, puri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>, guidkey: *const windows_core::GUID, pppolicy: *mut *mut u8, pcbpolicy: *mut u32, pcontext: *const u8, cbcontext: u32, dwreserved: usize) -> windows_core::Result<()>;);
}

impl IInternetSecurityMgrSite_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn EnableModeless(&self, fenable: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IInternetSession_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterNameSpace(&self, pcf: windows_core::Ref<'_, windows::Win32::System::Com::IClassFactory>, rclsid: *const windows_core::GUID, pwzprotocol: &windows_core::PCWSTR, cpatterns: u32, ppwzpatterns: *const windows_core::PCWSTR, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterNameSpace(&self, pcf: windows_core::Ref<'_, windows::Win32::System::Com::IClassFactory>, pszprotocol: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterMimeFilter(&self, pcf: windows_core::Ref<'_, windows::Win32::System::Com::IClassFactory>, rclsid: *const windows_core::GUID, pwztype: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterMimeFilter(&self, pcf: windows_core::Ref<'_, windows::Win32::System::Com::IClassFactory>, pwztype: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateBinding(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, szurl: &windows_core::PCWSTR, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, ppunk: windows_core::OutRef<'_, windows_core::IUnknown>, ppoinetprot: windows_core::OutRef<'_, windows::Win32::System::Com::Urlmon::IInternetProtocol>, dwoption: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSessionOption(&self, dwoption: u32, pbuffer: *const core::ffi::c_void, dwbufferlength: u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSessionOption(&self, dwoption: u32, pbuffer: *mut core::ffi::c_void, pdwbufferlength: *mut u32, dwreserved: u32) -> windows_core::Result<()>;);
}

impl IInternetThreadSwitch_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Prepare(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Continue(&self) -> windows_core::Result<()>;);
}

impl IInternetZoneManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetZoneAttributes(&self, dwzone: u32, pzoneattributes: *mut windows::Win32::System::Com::Urlmon::ZONEATTRIBUTES) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetZoneAttributes(&self, dwzone: u32, pzoneattributes: *const windows::Win32::System::Com::Urlmon::ZONEATTRIBUTES) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetZoneCustomPolicy(&self, dwzone: u32, guidkey: *const windows_core::GUID, pppolicy: *mut *mut u8, pcbpolicy: *mut u32, urlzonereg: windows::Win32::System::Com::Urlmon::URLZONEREG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetZoneCustomPolicy(&self, dwzone: u32, guidkey: *const windows_core::GUID, ppolicy: *const u8, cbpolicy: u32, urlzonereg: windows::Win32::System::Com::Urlmon::URLZONEREG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetZoneActionPolicy(&self, dwzone: u32, dwaction: u32, ppolicy: *mut u8, cbpolicy: u32, urlzonereg: windows::Win32::System::Com::Urlmon::URLZONEREG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetZoneActionPolicy(&self, dwzone: u32, dwaction: u32, ppolicy: *const u8, cbpolicy: u32, urlzonereg: windows::Win32::System::Com::Urlmon::URLZONEREG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PromptAction(&self, dwaction: u32, hwndparent: windows::Win32::Foundation::HWND, pwszurl: &windows_core::PCWSTR, pwsztext: &windows_core::PCWSTR, dwpromptflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LogAction(&self, dwaction: u32, pwszurl: &windows_core::PCWSTR, pwsztext: &windows_core::PCWSTR, dwlogflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateZoneEnumerator(&self, pdwenum: *mut u32, pdwcount: *mut u32, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetZoneAt(&self, dwenum: u32, dwindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn DestroyZoneEnumerator(&self, dwenum: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyTemplatePoliciesToZone(&self, dwtemplate: u32, dwzone: u32, dwreserved: u32) -> windows_core::Result<()>;);
}

impl IInternetZoneManagerEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetZoneActionPolicyEx(&self, dwzone: u32, dwaction: u32, ppolicy: *mut u8, cbpolicy: u32, urlzonereg: windows::Win32::System::Com::Urlmon::URLZONEREG, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetZoneActionPolicyEx(&self, dwzone: u32, dwaction: u32, ppolicy: *const u8, cbpolicy: u32, urlzonereg: windows::Win32::System::Com::Urlmon::URLZONEREG, dwflags: u32) -> windows_core::Result<()>;);
}

impl IInternetZoneManagerEx2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetZoneAttributesEx(&self, dwzone: u32, pzoneattributes: *mut windows::Win32::System::Com::Urlmon::ZONEATTRIBUTES, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetZoneSecurityState(&self, dwzoneindex: u32, frespectpolicy: windows_core::BOOL, pdwstate: *mut u32, pfpolicyencountered: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIESecurityState(&self, frespectpolicy: windows_core::BOOL, pdwstate: *mut u32, pfpolicyencountered: *mut windows_core::BOOL, fnocache: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FixUnsecureSettings(&self) -> windows_core::Result<()>;);
}

impl IMonikerProp_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn PutProperty(&self, mkp: windows::Win32::System::Com::Urlmon::MONIKERPROPERTY, val: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IPersistMoniker_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetClassID(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_default_method!(fn IsDirty(&self) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn Load(&self, ffullyavailable: windows_core::BOOL, pimkname: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pibc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, grfmode: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Save(&self, pimkname: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, fremember: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveCompleted(&self, pimkname: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pibc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCurMoniker(&self) -> windows_core::Result<windows::Win32::System::Com::IMoniker>;);
}

impl ISoftDistExt_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ProcessSoftDist(&self, szcdfurl: &windows_core::PCWSTR, psoftdistelement: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLElement>, lpsdi: *mut windows::Win32::System::Com::Urlmon::SOFTDISTINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFirstCodeBase(&self, szcodebase: *const windows_core::PCWSTR, dwmaxsize: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNextCodeBase(&self, szcodebase: *const windows_core::PCWSTR, dwmaxsize: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AsyncInstallDistributionUnit(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pvreserved: *const core::ffi::c_void, flags: u32, lpcbh: *const windows::Win32::System::Com::Urlmon::CODEBASEHOLD) -> windows_core::Result<()>;);
}

impl IUriBuilderFactory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateIUriBuilder(&self, dwflags: u32, dwreserved: usize) -> windows_core::Result<windows::Win32::System::Com::IUriBuilder>;);
    impl_com_contract_result_method!(fn CreateInitializedIUriBuilder(&self, dwflags: u32, dwreserved: usize) -> windows_core::Result<windows::Win32::System::Com::IUriBuilder>;);
}

impl IUriContainer_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetIUri(&self) -> windows_core::Result<windows::Win32::System::Com::IUri>;);
}

impl IWinInetCacheHints_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetCacheExtension(&self, pwzext: &windows_core::PCWSTR, pszcachefile: *mut core::ffi::c_void, pcbcachefile: *mut u32, pdwwinineterror: *mut u32, pdwreserved: *mut u32) -> windows_core::Result<()>;);
}

impl IWinInetCacheHints2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetCacheExtension2(&self, pwzext: &windows_core::PCWSTR, pwzcachefile: windows_core::PWSTR, pcchcachefile: *mut u32, pdwwinineterror: *mut u32, pdwreserved: *mut u32) -> windows_core::Result<()>;);
}

impl IWinInetFileStream_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetHandleForUnlock(&self, hwininetlockhandle: usize, dwreserved: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDeleteFile(&self, dwreserved: usize) -> windows_core::Result<()>;);
}

impl IWinInetHttpInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn QueryInfo(&self, dwoption: u32, pbuffer: *mut core::ffi::c_void, pcbbuf: *mut u32, pdwflags: *mut u32, pdwreserved: *mut u32) -> windows_core::Result<()>;);
}

impl IWinInetInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn QueryOption(&self, dwoption: u32, pbuffer: *mut core::ffi::c_void, pcbbuf: *mut u32) -> windows_core::Result<()>;);
}

impl IWinInetHttpTimeouts_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetRequestTimeouts(&self, pdwconnecttimeout: *mut u32, pdwsendtimeout: *mut u32, pdwreceivetimeout: *mut u32) -> windows_core::Result<()>;);
}

impl IWrappedProtocol_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetWrapperCode(&self, pncode: *mut i32, dwreserved: usize) -> windows_core::Result<()>;);
}

impl IZoneIdentifier_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetId(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetId(&self, dwzone: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self) -> windows_core::Result<()>;);
}

impl IZoneIdentifier2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetLastWriterPackageFamilyName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn SetLastWriterPackageFamilyName(&self, packagefamilyname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveLastWriterPackageFamilyName(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAppZoneId(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetAppZoneId(&self, zone: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAppZoneId(&self) -> windows_core::Result<()>;);
}

impl IEnumNetCfgBindingInterface_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<INetCfgBindingInterface>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self, ppenum: *const Option<windows::Win32::NetworkManagement::NetManagement::IEnumNetCfgBindingInterface>) -> windows_core::Result<()>;);
}

impl IEnumNetCfgBindingPath_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<INetCfgBindingPath>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self, ppenum: *const Option<windows::Win32::NetworkManagement::NetManagement::IEnumNetCfgBindingPath>) -> windows_core::Result<()>;);
}

impl IEnumNetCfgComponent_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<INetCfgComponent>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self, ppenum: *const Option<windows::Win32::NetworkManagement::NetManagement::IEnumNetCfgComponent>) -> windows_core::Result<()>;);
}

impl INetCfg_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pvreserved: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Uninitialize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Apply(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumComponents(&self, pguidclass: *const windows_core::GUID, ppenumcomponent: windows_core::OutRef<'_, windows::Win32::NetworkManagement::NetManagement::IEnumNetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindComponent(&self, pszwinfid: &windows_core::PCWSTR, pcomponent: windows_core::OutRef<'_, INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryNetCfgClass(&self, pguidclass: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl INetCfgBindingInterface_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self, ppszwinterfacename: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUpperComponent(&self, ppnccitem: windows_core::OutRef<'_, INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLowerComponent(&self, ppnccitem: windows_core::OutRef<'_, INetCfgComponent>) -> windows_core::Result<()>;);
}

impl INetCfgBindingPath_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn IsSamePathAs(&self, ppath: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsSubPathOf(&self, ppath: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsEnabled(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Enable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPathToken(&self, ppszwpathtoken: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOwner(&self, ppcomponent: windows_core::OutRef<'_, INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDepth(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn EnumBindingInterfaces(&self, ppenuminterface: windows_core::OutRef<'_, windows::Win32::NetworkManagement::NetManagement::IEnumNetCfgBindingInterface>) -> windows_core::Result<()>;);
}

impl INetCfgClass_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn FindComponent(&self, pszwinfid: &windows_core::PCWSTR, ppnccitem: windows_core::OutRef<'_, INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumComponents(&self, ppenumcomponent: windows_core::OutRef<'_, windows::Win32::NetworkManagement::NetManagement::IEnumNetCfgComponent>) -> windows_core::Result<()>;);
}

impl INetCfgClassSetup_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SelectAndInstall(&self, hwndparent: windows::Win32::Foundation::HWND, pobotoken: *const windows::Win32::NetworkManagement::NetManagement::OBO_TOKEN, ppnccitem: windows_core::OutRef<'_, INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Install(&self, pszwinfid: &windows_core::PCWSTR, pobotoken: *const windows::Win32::NetworkManagement::NetManagement::OBO_TOKEN, dwsetupflags: u32, dwupgradefrombuildno: u32, pszwanswerfile: &windows_core::PCWSTR, pszwanswersections: &windows_core::PCWSTR, ppnccitem: windows_core::OutRef<'_, INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeInstall(&self, pcomponent: windows_core::Ref<'_, INetCfgComponent>, pobotoken: *const windows::Win32::NetworkManagement::NetManagement::OBO_TOKEN, pmszwrefs: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
}

impl INetCfgClassSetup2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn UpdateNonEnumeratedComponent(&self, picomp: windows_core::Ref<'_, INetCfgComponent>, dwsetupflags: u32, dwupgradefrombuildno: u32) -> windows_core::Result<()>;);
}

impl INetCfgComponent_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDisplayName(&self, ppszwdisplayname: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDisplayName(&self, pszwdisplayname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHelpText(&self, pszwhelptext: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetId(&self, ppszwid: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCharacteristics(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetInstanceGuid(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPnpDevNodeId(&self, ppszwdevnodeid: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetClassGuid(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBindName(&self, ppszwbindname: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceStatus(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn OpenParamKey(&self, phkey: *mut windows::Win32::System::Registry::HKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RaisePropertyUi(&self, hwndparent: windows::Win32::Foundation::HWND, dwflags: u32, punkcontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl INetCfgComponentBindings_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn BindTo(&self, pnccitem: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnbindFrom(&self, pnccitem: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SupportsBindingInterface(&self, dwflags: u32, pszwinterfacename: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsBoundTo(&self, pnccitem: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsBindableTo(&self, pnccitem: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumBindingPaths(&self, dwflags: u32, ppienum: windows_core::OutRef<'_, windows::Win32::NetworkManagement::NetManagement::IEnumNetCfgBindingPath>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveBefore(&self, pncbitemsrc: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>, pncbitemdest: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveAfter(&self, pncbitemsrc: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>, pncbitemdest: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
}

impl INetCfgComponentControl_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, picomp: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>, pinetcfg: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfg>, finstalling: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ApplyRegistryChanges(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ApplyPnpChanges(&self, picallback: windows_core::Ref<'_, INetCfgPnpReconfigCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CancelChanges(&self) -> windows_core::Result<()>;);
}

impl INetCfgComponentNotifyBinding_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn QueryBindingPath(&self, dwchangeflag: u32, pipath: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NotifyBindingPath(&self, dwchangeflag: u32, pipath: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
}

impl INetCfgComponentNotifyGlobal_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetSupportedNotifications(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SysQueryBindingPath(&self, dwchangeflag: u32, pipath: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SysNotifyBindingPath(&self, dwchangeflag: u32, pipath: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgBindingPath>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SysNotifyComponent(&self, dwchangeflag: u32, picomp: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>) -> windows_core::Result<()>;);
}

impl INetCfgComponentPropertyUi_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn QueryPropertyUi(&self, punkreserved: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetContext(&self, punkreserved: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MergePropPages(&self, pdwdefpages: *mut u32, pahpspprivate: *mut *mut u8, pcpages: *mut u32, hwndparent: windows::Win32::Foundation::HWND, pszstartpage: *const windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ValidateProperties(&self, hwndsheet: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ApplyProperties(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CancelProperties(&self) -> windows_core::Result<()>;);
}

impl INetCfgComponentSetup_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Install(&self, dwsetupflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Upgrade(&self, dwsetupflags: u32, dwupgradefombuildno: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReadAnswerFile(&self, pszwanswerfile: &windows_core::PCWSTR, pszwanswersections: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Removing(&self) -> windows_core::Result<()>;);
}

impl INetCfgComponentSysPrep_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SaveAdapterParameters(&self, pncsp: windows_core::Ref<'_, INetCfgSysPrep>, pszwanswersections: &windows_core::PCWSTR, padapterinstanceguid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RestoreAdapterParameters(&self, pszwanswerfile: &windows_core::PCWSTR, pszwanswersection: &windows_core::PCWSTR, padapterinstanceguid: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl INetCfgComponentUpperEdge_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetInterfaceIdsForAdapter(&self, padapter: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>, pdwnuminterfaces: *mut u32, ppguidinterfaceids: *mut *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddInterfacesToAdapter(&self, padapter: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>, dwnuminterfaces: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveInterfacesFromAdapter(&self, padapter: windows_core::Ref<'_, windows::Win32::NetworkManagement::NetManagement::INetCfgComponent>, dwnuminterfaces: u32, pguidinterfaceids: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl INetCfgLock_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AcquireWriteLock(&self, cmstimeout: u32, pszwclientdescription: &windows_core::PCWSTR, ppszwclientdescription: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseWriteLock(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsWriteLocked(&self, ppszwclientdescription: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
}

impl INetCfgPnpReconfigCallback_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SendPnpReconfig(&self, layer: windows::Win32::NetworkManagement::NetManagement::NCPNP_RECONFIG_LAYER, pszwupper: &windows_core::PCWSTR, pszwlower: &windows_core::PCWSTR, pvdata: *const core::ffi::c_void, dwsizeofdata: u32) -> windows_core::Result<()>;);
}

impl INetCfgSysPrep_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn HrSetupSetFirstDword(&self, pwszsection: &windows_core::PCWSTR, pwszkey: &windows_core::PCWSTR, dwvalue: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrSetupSetFirstString(&self, pwszsection: &windows_core::PCWSTR, pwszkey: &windows_core::PCWSTR, pwszvalue: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrSetupSetFirstStringAsBool(&self, pwszsection: &windows_core::PCWSTR, pwszkey: &windows_core::PCWSTR, fvalue: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HrSetupSetFirstMultiSzField(&self, pwszsection: &windows_core::PCWSTR, pwszkey: &windows_core::PCWSTR, pmszvalue: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl INetLanConnectionUiInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDeviceGuid(&self) -> windows_core::Result<windows_core::GUID>;);
}

impl INetRasConnectionIpUiInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetUiInfo(&self, pinfo: *mut windows::Win32::NetworkManagement::NetManagement::RASCON_IPUI) -> windows_core::Result<()>;);
}

impl IProvisioningDomain_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Add(&self, pszwpathtofolder: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Query(&self, pszwdomain: &windows_core::PCWSTR, pszwlanguage: &windows_core::PCWSTR, pszwxpathquery: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMNodeList>;);
}

impl IProvisioningProfileWireless_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateProfile(&self, bstrxmlwirelessconfigprofile: &windows_core::BSTR, bstrxmlconnectionconfigprofile: &windows_core::BSTR, padapterinstanceguid: *const windows_core::GUID) -> windows_core::Result<u32>;);
}

impl IItemEnumerator_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Current(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
}

impl ISettingsContext_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Serialize(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, ptarget: windows_core::Ref<'_, ITargetInfo>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Deserialize(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, ptarget: windows_core::Ref<'_, ITargetInfo>, pppresults: *mut *mut Option<ISettingsResult>) -> windows_core::Result<usize>;);
    impl_com_contract_result_method!(fn SetUserData(&self, puserdata: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUserData(&self) -> windows_core::Result<*mut core::ffi::c_void>;);
    impl_com_contract_result_method!(fn GetNamespaces(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>;);
    impl_com_contract_result_method!(fn GetStoredSettings(&self, pidentity: windows_core::Ref<'_, ISettingsIdentity>, ppaddedsettings: windows_core::OutRef<'_, windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>, ppmodifiedsettings: windows_core::OutRef<'_, windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>, ppdeletedsettings: windows_core::OutRef<'_, windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RevertSetting(&self, pidentity: windows_core::Ref<'_, ISettingsIdentity>, pwzsetting: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl ISettingsEngine_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetNamespaces(&self, flags: windows::Win32::System::SettingsManagementInfrastructure::WcmNamespaceEnumerationFlags, reserved: *const core::ffi::c_void) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>;);
    impl_com_contract_result_method!(fn GetNamespace(&self, settingsid: windows_core::Ref<'_, ISettingsIdentity>, access: windows::Win32::System::SettingsManagementInfrastructure::WcmNamespaceAccess, reserved: *const core::ffi::c_void) -> windows_core::Result<ISettingsNamespace>;);
    impl_com_contract_result_method!(fn GetErrorDescription(&self, hresult: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn CreateSettingsIdentity(&self) -> windows_core::Result<ISettingsIdentity>;);
    impl_com_contract_result_method!(fn GetStoreStatus(&self, reserved: *const core::ffi::c_void) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::WcmUserStatus>;);
    impl_com_contract_result_method!(fn LoadStore(&self, flags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnloadStore(&self, reserved: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterNamespace(&self, settingsid: windows_core::Ref<'_, ISettingsIdentity>, stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, pushsettings: windows_core::BOOL) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn UnregisterNamespace(&self, settingsid: windows_core::Ref<'_, ISettingsIdentity>, removesettings: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateTargetInfo(&self) -> windows_core::Result<ITargetInfo>;);
    impl_com_contract_result_method!(fn GetTargetInfo(&self) -> windows_core::Result<ITargetInfo>;);
    impl_com_contract_result_method!(fn SetTargetInfo(&self, target: windows_core::Ref<'_, ITargetInfo>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateSettingsContext(&self, flags: u32, reserved: *const core::ffi::c_void) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsContext>;);
    impl_com_contract_result_method!(fn SetSettingsContext(&self, settingscontext: windows_core::Ref<'_, windows::Win32::System::SettingsManagementInfrastructure::ISettingsContext>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ApplySettingsContext(&self, settingscontext: windows_core::Ref<'_, windows::Win32::System::SettingsManagementInfrastructure::ISettingsContext>, pppwzidentities: *mut *mut windows_core::PWSTR) -> windows_core::Result<usize>;);
    impl_com_contract_result_method!(fn GetSettingsContext(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsContext>;);
}

impl ISettingsIdentity_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetAttribute(&self, reserved: *const core::ffi::c_void, name: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetAttribute(&self, reserved: *const core::ffi::c_void, name: &windows_core::PCWSTR, value: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFlags(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetFlags(&self, flags: u32) -> windows_core::Result<()>;);
}

impl ISettingsItem_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetValue(&self, value: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSettingType(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::WcmSettingType>;);
    impl_com_contract_result_method!(fn GetDataType(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::WcmDataType>;);
    impl_com_contract_result_method!(fn GetValueRaw(&self, data: *mut *mut u8) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetValueRaw(&self, datatype: i32, data: *const u8, datasize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HasChild(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Children(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>;);
    impl_com_contract_result_method!(fn GetChild(&self, name: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsItem>;);
    impl_com_contract_result_method!(fn GetSettingByPath(&self, path: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsItem>;);
    impl_com_contract_result_method!(fn CreateSettingByPath(&self, path: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsItem>;);
    impl_com_contract_result_method!(fn RemoveSettingByPath(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetListKeyInformation(&self, keyname: *mut windows_core::BSTR) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::WcmDataType>;);
    impl_com_contract_result_method!(fn CreateListElement(&self, keydata: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsItem>;);
    impl_com_contract_result_method!(fn RemoveListElement(&self, elementname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Attributes(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>;);
    impl_com_contract_result_method!(fn GetAttribute(&self, name: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetPath(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetRestrictionFacets(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::WcmRestrictionFacets>;);
    impl_com_contract_result_method!(fn GetRestriction(&self, restrictionfacet: windows::Win32::System::SettingsManagementInfrastructure::WcmRestrictionFacets) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetKeyValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
}

impl ISettingsNamespace_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetIdentity(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsIdentity>;);
    impl_com_contract_result_method!(fn Settings(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>;);
    impl_com_contract_result_method!(fn Save(&self, pushsettings: windows_core::BOOL) -> windows_core::Result<ISettingsResult>;);
    impl_com_contract_result_method!(fn GetSettingByPath(&self, path: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsItem>;);
    impl_com_contract_result_method!(fn CreateSettingByPath(&self, path: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::ISettingsItem>;);
    impl_com_contract_result_method!(fn RemoveSettingByPath(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAttribute(&self, name: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
}

impl ISettingsResult_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetErrorCode(&self) -> windows_core::Result<windows_core::HRESULT>;);
    impl_com_contract_result_method!(fn GetContextDescription(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetLine(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetColumn(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetSource(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl ITargetInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetTargetMode(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::WcmTargetMode>;);
    impl_com_contract_result_method!(fn SetTargetMode(&self, targetmode: windows::Win32::System::SettingsManagementInfrastructure::WcmTargetMode) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTemporaryStoreLocation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetTemporaryStoreLocation(&self, temporarystorelocation: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTargetID(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetTargetID(&self, targetid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTargetProcessorArchitecture(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetTargetProcessorArchitecture(&self, processorarchitecture: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, offline: windows_core::BOOL, property: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetProperty(&self, offline: windows_core::BOOL, property: &windows_core::PCWSTR, value: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEnumerator(&self) -> windows_core::Result<windows::Win32::System::SettingsManagementInfrastructure::IItemEnumerator>;);
    impl_com_contract_result_method!(fn ExpandTarget(&self, offline: windows_core::BOOL, location: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ExpandTargetPath(&self, offline: windows_core::BOOL, location: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetModulePath(&self, module: &windows_core::PCWSTR, path: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadModule(&self, module: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::HMODULE>;);
    impl_com_contract_result_method!(fn SetWow64Context(&self, installermodule: &windows_core::PCWSTR, wow64context: *const u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TranslateWow64(&self, clientarchitecture: &windows_core::PCWSTR, value: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetSchemaHiveLocation(&self, pwzhivedir: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSchemaHiveLocation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetSchemaHiveMountName(&self, pwzmountname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSchemaHiveMountName(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl AsyncIAssociatedIdentityProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_AssociateIdentity(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_AssociateIdentity(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Begin_DisassociateIdentity(&self, hwndparent: windows::Win32::Foundation::HWND, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_DisassociateIdentity(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_ChangeCredential(&self, hwndparent: windows::Win32::Foundation::HWND, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_ChangeCredential(&self) -> windows_core::Result<()>;);
}

impl AsyncIConnectedIdentityProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_ConnectIdentity(&self, authbuffer: *const u8, authbuffersize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_ConnectIdentity(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_DisconnectIdentity(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_DisconnectIdentity(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_IsConnected(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_IsConnected(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Begin_GetUrl(&self, identifier: windows::Win32::Security::Authentication::Identity::Provider::IDENTITY_URL, context: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetUrl(&self, postdata: *mut windows::Win32::System::Variant::VARIANT, url: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_GetAccountState(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetAccountState(&self) -> windows_core::Result<windows::Win32::Security::Authentication::Identity::Provider::ACCOUNT_STATE>;);
}

impl AsyncIIdentityAdvise_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_IdentityUpdated(&self, dwidentityupdateevents: u32, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_IdentityUpdated(&self) -> windows_core::Result<()>;);
}

impl AsyncIIdentityAuthentication_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_SetIdentityCredential(&self, credbuffer: *const u8, credbufferlength: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_SetIdentityCredential(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_ValidateIdentityCredential(&self, credbuffer: *const u8, credbufferlength: u32, ppidentityproperties: windows_core::OutRef<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_ValidateIdentityCredential(&self, ppidentityproperties: windows_core::OutRef<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
}

impl AsyncIIdentityProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_GetIdentityEnum(&self, eidentitytype: windows::Win32::Security::Authentication::Identity::Provider::IDENTITY_TYPE, pfilterkey: *const windows::Win32::Foundation::PROPERTYKEY, pfilterpropvarvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetIdentityEnum(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown>;);
    impl_com_contract_result_method!(fn Begin_Create(&self, lpszusername: &windows_core::PCWSTR, pkeywordstoadd: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_Create(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Begin_Import(&self, ppropertystore: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_Import(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_Delete(&self, lpszuniqueid: &windows_core::PCWSTR, pkeywordstodelete: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_Delete(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_FindByUniqueID(&self, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_FindByUniqueID(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Begin_GetProviderPropertyStore(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetProviderPropertyStore(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Begin_Advise(&self, pidentityadvise: windows_core::Ref<'_, IIdentityAdvise>, dwidentityupdateevents: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_Advise(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Begin_UnAdvise(&self, dwcookie: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_UnAdvise(&self) -> windows_core::Result<()>;);
}

impl AsyncIIdentityStore_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_GetCount(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Begin_GetAt(&self, dwprovider: u32, pprovguid: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetAt(&self, pprovguid: *mut windows_core::GUID, ppidentityprovider: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_AddToCache(&self, lpszuniqueid: &windows_core::PCWSTR, providerguid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_AddToCache(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_ConvertToSid(&self, lpszuniqueid: &windows_core::PCWSTR, providerguid: *const windows_core::GUID, cbsid: u16, psid: *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_ConvertToSid(&self, psid: *mut u8, pcbrequiredsid: *mut u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_EnumerateIdentities(&self, eidentitytype: windows::Win32::Security::Authentication::Identity::Provider::IDENTITY_TYPE, pfilterkey: *const windows::Win32::Foundation::PROPERTYKEY, pfilterpropvarvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_EnumerateIdentities(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown>;);
    impl_com_contract_result_method!(fn Begin_Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_Reset(&self) -> windows_core::Result<()>;);
}

impl AsyncIIdentityStoreEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_CreateConnectedIdentity(&self, localname: &windows_core::PCWSTR, connectedname: &windows_core::PCWSTR, providerguid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_CreateConnectedIdentity(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_DeleteConnectedIdentity(&self, connectedname: &windows_core::PCWSTR, providerguid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_DeleteConnectedIdentity(&self) -> windows_core::Result<()>;);
}

impl IAssociatedIdentityProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AssociateIdentity(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn DisassociateIdentity(&self, hwndparent: windows::Win32::Foundation::HWND, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ChangeCredential(&self, hwndparent: windows::Win32::Foundation::HWND, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IConnectedIdentityProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ConnectIdentity(&self, authbuffer: *const u8, authbuffersize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisconnectIdentity(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsConnected(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetUrl(&self, identifier: windows::Win32::Security::Authentication::Identity::Provider::IDENTITY_URL, context: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, postdata: *mut windows::Win32::System::Variant::VARIANT, url: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAccountState(&self) -> windows_core::Result<windows::Win32::Security::Authentication::Identity::Provider::ACCOUNT_STATE>;);
}

impl IIdentityAdvise_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn IdentityUpdated(&self, dwidentityupdateevents: &windows::Win32::Security::Authentication::Identity::Provider::IdentityUpdateEvent, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IIdentityAuthentication_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetIdentityCredential(&self, credbuffer: *const u8, credbufferlength: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ValidateIdentityCredential(&self, credbuffer: *const u8, credbufferlength: u32, ppidentityproperties: windows_core::OutRef<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
}

impl IIdentityProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetIdentityEnum(&self, eidentitytype: windows::Win32::Security::Authentication::Identity::Provider::IDENTITY_TYPE, pfilterkey: *const windows::Win32::Foundation::PROPERTYKEY, pfilterpropvarvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown>;);
    impl_com_contract_result_method!(fn Create(&self, lpszusername: &windows_core::PCWSTR, pppropertystore: windows_core::OutRef<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, pkeywordstoadd: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Import(&self, ppropertystore: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Delete(&self, lpszuniqueid: &windows_core::PCWSTR, pkeywordstodelete: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindByUniqueID(&self, lpszuniqueid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn GetProviderPropertyStore(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Advise(&self, pidentityadvise: windows_core::Ref<'_, windows::Win32::Security::Authentication::Identity::Provider::IIdentityAdvise>, dwidentityupdateevents: &windows::Win32::Security::Authentication::Identity::Provider::IdentityUpdateEvent) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn UnAdvise(&self, dwcookie: u32) -> windows_core::Result<()>;);
}

impl IIdentityStore_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, dwprovider: u32, pprovguid: *mut windows_core::GUID, ppidentityprovider: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddToCache(&self, lpszuniqueid: &windows_core::PCWSTR, providerguid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertToSid(&self, lpszuniqueid: &windows_core::PCWSTR, providerguid: *const windows_core::GUID, cbsid: u16, psid: *mut u8, pcbrequiredsid: *mut u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumerateIdentities(&self, eidentitytype: windows::Win32::Security::Authentication::Identity::Provider::IDENTITY_TYPE, pfilterkey: *const windows::Win32::Foundation::PROPERTYKEY, pfilterpropvarvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
}

impl IIdentityStoreEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateConnectedIdentity(&self, localname: &windows_core::PCWSTR, connectedname: &windows_core::PCWSTR, providerguid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteConnectedIdentity(&self, connectedname: &windows_core::PCWSTR, providerguid: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IDirectWriterLock_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn WaitForWriteAccess(&self, dwtimeout: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseWriteAccess(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HaveWriteAccess(&self) -> windows_core::Result<()>;);
}

impl IEnumSTATPROPSETSTG_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn Next(&self, celt: u32, rgelt: *mut windows::Win32::System::Com::StructuredStorage::STATPROPSETSTG, pceltfetched: *mut u32) -> windows_core::HRESULT;);
    impl_com_contract_default_method!(fn Skip(&self, celt: u32) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IEnumSTATPROPSETSTG>;);
}

impl IEnumSTATPROPSTG_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn Next(&self, celt: u32, rgelt: *mut windows::Win32::System::Com::StructuredStorage::STATPROPSTG, pceltfetched: *mut u32) -> windows_core::HRESULT;);
    impl_com_contract_default_method!(fn Skip(&self, celt: u32) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IEnumSTATPROPSTG>;);
}

impl IEnumSTATSTG_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut windows::Win32::System::Com::STATSTG, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IEnumSTATSTG>;);
}

impl IFillLockBytes_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn FillAppend(&self, pv: *const core::ffi::c_void, cb: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn FillAt(&self, uloffset: u64, pv: *const core::ffi::c_void, cb: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetFillSize(&self, ulsize: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Terminate(&self, bcanceled: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl ILayoutStorage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn LayoutScript(&self, pstoragelayout: *const windows::Win32::System::Com::StorageLayout, nentries: u32, glfinterleavedflag: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginMonitor(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndMonitor(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReLayoutDocfile(&self, pwcsnewdfname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReLayoutDocfileOnILockBytes(&self, pilockbytes: windows_core::Ref<'_, ILockBytes>) -> windows_core::Result<()>;);
}

impl ILockBytes_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ReadAt(&self, uloffset: u64, pv: *mut core::ffi::c_void, cb: u32, pcbread: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteAt(&self, uloffset: u64, pv: *const core::ffi::c_void, cb: u32, pcbwritten: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Flush(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSize(&self, cb: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockRegion(&self, liboffset: u64, cb: u64, dwlocktype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockRegion(&self, liboffset: u64, cb: u64, dwlocktype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Stat(&self, pstatstg: *mut windows::Win32::System::Com::STATSTG, grfstatflag: u32) -> windows_core::Result<()>;);
}

impl IPersistStorage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn IsDirty(&self) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn InitNew(&self, pstg: windows_core::Ref<'_, IStorage>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Load(&self, pstg: windows_core::Ref<'_, IStorage>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Save(&self, pstgsave: windows_core::Ref<'_, IStorage>, fsameasload: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveCompleted(&self, pstgnew: windows_core::Ref<'_, IStorage>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HandsOffStorage(&self) -> windows_core::Result<()>;);
}

impl IPersist_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetClassID(&self) -> windows_core::Result<windows_core::GUID>;);
}

impl IPropertyBag_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Read(&self, pszpropname: &windows_core::PCWSTR, pvar: *mut windows::Win32::System::Variant::VARIANT, perrorlog: windows_core::Ref<'_, windows::Win32::System::Com::IErrorLog>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Write(&self, pszpropname: &windows_core::PCWSTR, pvar: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IPropertyBag2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Read(&self, cproperties: u32, ppropbag: *const windows::Win32::System::Com::StructuredStorage::PROPBAG2, perrlog: windows_core::Ref<'_, windows::Win32::System::Com::IErrorLog>, pvarvalue: *mut windows::Win32::System::Variant::VARIANT, phrerror: *mut windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Write(&self, cproperties: u32, ppropbag: *const windows::Win32::System::Com::StructuredStorage::PROPBAG2, pvarvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CountProperties(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetPropertyInfo(&self, iproperty: u32, cproperties: u32, ppropbag: *mut windows::Win32::System::Com::StructuredStorage::PROPBAG2, pcproperties: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadObject(&self, pstrname: &windows_core::PCWSTR, dwhint: u32, punkobject: windows_core::Ref<'_, windows_core::IUnknown>, perrlog: windows_core::Ref<'_, windows::Win32::System::Com::IErrorLog>) -> windows_core::Result<()>;);
}

impl IPropertySetStorage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Create(&self, rfmtid: *const windows_core::GUID, pclsid: *const windows_core::GUID, grfflags: u32, grfmode: u32) -> windows_core::Result<IPropertyStorage>;);
    impl_com_contract_result_method!(fn Open(&self, rfmtid: *const windows_core::GUID, grfmode: u32) -> windows_core::Result<IPropertyStorage>;);
    impl_com_contract_result_method!(fn Delete(&self, rfmtid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Enum(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IEnumSTATPROPSETSTG>;);
}

impl IPropertyStorage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ReadMultiple(&self, cpspec: u32, rgpspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC, rgpropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteMultiple(&self, cpspec: u32, rgpspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC, rgpropvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, propidnamefirst: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteMultiple(&self, cpspec: u32, rgpspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReadPropertyNames(&self, cpropid: u32, rgpropid: *const u32, rglpwstrname: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WritePropertyNames(&self, cpropid: u32, rgpropid: *const u32, rglpwstrname: *const windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeletePropertyNames(&self, cpropid: u32, rgpropid: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Commit(&self, grfcommitflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Revert(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Enum(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IEnumSTATPROPSTG>;);
    impl_com_contract_result_method!(fn SetTimes(&self, pctime: *const windows::Win32::Foundation::FILETIME, patime: *const windows::Win32::Foundation::FILETIME, pmtime: *const windows::Win32::Foundation::FILETIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClass(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Stat(&self, pstatpsstg: *mut windows::Win32::System::Com::StructuredStorage::STATPROPSETSTG) -> windows_core::Result<()>;);
}

impl IRootStorage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SwitchToFile(&self, pszfile: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IStorage_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateStream(&self, pwcsname: &windows_core::PCWSTR, grfmode: windows::Win32::System::Com::STGM, reserved1: u32, reserved2: u32) -> windows_core::Result<windows::Win32::System::Com::IStream>;);
    impl_com_contract_result_method!(fn OpenStream(&self, pwcsname: &windows_core::PCWSTR, reserved1: *const core::ffi::c_void, grfmode: windows::Win32::System::Com::STGM, reserved2: u32) -> windows_core::Result<windows::Win32::System::Com::IStream>;);
    impl_com_contract_result_method!(fn CreateStorage(&self, pwcsname: &windows_core::PCWSTR, grfmode: windows::Win32::System::Com::STGM, reserved1: u32, reserved2: u32) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IStorage>;);
    impl_com_contract_result_method!(fn OpenStorage(&self, pwcsname: &windows_core::PCWSTR, pstgpriority: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>, grfmode: windows::Win32::System::Com::STGM, snbexclude: *const *const u16, reserved: u32) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IStorage>;);
    impl_com_contract_result_method!(fn CopyTo(&self, ciidexclude: u32, rgiidexclude: *const windows_core::GUID, snbexclude: *const *const u16, pstgdest: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveElementTo(&self, pwcsname: &windows_core::PCWSTR, pstgdest: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>, pwcsnewname: &windows_core::PCWSTR, grfflags: &windows::Win32::System::Com::StructuredStorage::STGMOVE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Commit(&self, grfcommitflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Revert(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumElements(&self, reserved1: u32, reserved2: *const core::ffi::c_void, reserved3: u32) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IEnumSTATSTG>;);
    impl_com_contract_result_method!(fn DestroyElement(&self, pwcsname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RenameElement(&self, pwcsoldname: &windows_core::PCWSTR, pwcsnewname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetElementTimes(&self, pwcsname: &windows_core::PCWSTR, pctime: *const windows::Win32::Foundation::FILETIME, patime: *const windows::Win32::Foundation::FILETIME, pmtime: *const windows::Win32::Foundation::FILETIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClass(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStateBits(&self, grfstatebits: u32, grfmask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Stat(&self, pstatstg: *mut windows::Win32::System::Com::STATSTG, grfstatflag: u32) -> windows_core::Result<()>;);
}

impl IWSMan_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateSession(&self, connection: &windows_core::BSTR, flags: i32, connectionoptions: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CreateConnectionOptions(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CommandLine(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Error(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IWSManConnectionOptions_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn UserName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetUserName(&self, name: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPassword(&self, password: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IWSManConnectionOptionsEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CertificateThumbprint(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetCertificateThumbprint(&self, thumbprint: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IWSManConnectionOptionsEx2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetProxy(&self, accesstype: i32, authenticationmechanism: i32, username: &windows_core::BSTR, password: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProxyIEConfig(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ProxyWinHttpConfig(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ProxyAutoDetect(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ProxyNoProxyServer(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ProxyAuthenticationUseNegotiate(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ProxyAuthenticationUseBasic(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ProxyAuthenticationUseDigest(&self) -> windows_core::Result<i32>;);
}

impl IWSManEnumerator_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ReadItem(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn AtEndOfStream(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Error(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IWSManEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateResourceLocator(&self, strresourcelocator: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn SessionFlagUTF8(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagCredUsernamePassword(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagSkipCACheck(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagSkipCNCheck(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagUseDigest(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagUseNegotiate(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagUseBasic(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagUseKerberos(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagNoEncryption(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagEnableSPNServerPort(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagUseNoAuthentication(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagNonXmlText(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagReturnEPR(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagReturnObjectAndEPR(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetErrorMessage(&self, errornumber: u32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn EnumerationFlagHierarchyDeep(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagHierarchyShallow(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagHierarchyDeepBasePropsOnly(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagReturnObject(&self) -> windows_core::Result<i32>;);
}

impl IWSManEx2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SessionFlagUseClientCertificate(&self) -> windows_core::Result<i32>;);
}

impl IWSManEx3_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SessionFlagUTF16(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagUseCredSsp(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagAssociationInstance(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn EnumerationFlagAssociatedInstance(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagSkipRevocationCheck(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagAllowNegotiateImplicitCredentials(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SessionFlagUseSsl(&self) -> windows_core::Result<i32>;);
}

impl IWSManInternal_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ConfigSDDL(&self, session: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, resourceuri: &windows::Win32::System::Variant::VARIANT, flags: i32) -> windows_core::Result<windows_core::BSTR>;);
}

impl IWSManResourceLocator_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetResourceURI(&self, uri: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResourceURI(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn AddSelector(&self, resourceselname: &windows_core::BSTR, selvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearSelectors(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FragmentPath(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetFragmentPath(&self, text: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FragmentDialect(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetFragmentDialect(&self, text: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddOption(&self, optionname: &windows_core::BSTR, optionvalue: &windows::Win32::System::Variant::VARIANT, mustcomply: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMustUnderstandOptions(&self, mustunderstand: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MustUnderstandOptions(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn ClearOptions(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Error(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IWSManSession_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Get(&self, resourceuri: &windows::Win32::System::Variant::VARIANT, flags: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Put(&self, resourceuri: &windows::Win32::System::Variant::VARIANT, resource: &windows_core::BSTR, flags: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Create(&self, resourceuri: &windows::Win32::System::Variant::VARIANT, resource: &windows_core::BSTR, flags: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Delete(&self, resourceuri: &windows::Win32::System::Variant::VARIANT, flags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, actionuri: &windows_core::BSTR, resourceuri: &windows::Win32::System::Variant::VARIANT, parameters: &windows_core::BSTR, flags: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Enumerate(&self, resourceuri: &windows::Win32::System::Variant::VARIANT, filter: &windows_core::BSTR, dialect: &windows_core::BSTR, flags: i32) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Identify(&self, flags: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Error(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn BatchItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetBatchItems(&self, value: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Timeout(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetTimeout(&self, value: i32) -> windows_core::Result<()>;);
}

impl AsyncIFtpAuthenticationProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_AuthenticateUser(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR, pszpassword: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_AuthenticateUser(&self, ppszcanonicalusername: *mut windows_core::PWSTR, pfauthenticated: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl AsyncIFtpAuthorizationProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_GetUserAccessPermission(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszvirtualpath: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetUserAccessPermission(&self) -> windows_core::Result<windows::Win32::System::Iis::FTP_ACCESS>;);
}

impl AsyncIFtpHomeDirectoryProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_GetUserHomeDirectoryData(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_GetUserHomeDirectoryData(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl AsyncIFtpLogProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_Log(&self, ploggingparameters: *const windows::Win32::System::Iis::LOGGING_PARAMETERS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_Log(&self) -> windows_core::Result<()>;);
}

impl AsyncIFtpPostprocessProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_HandlePostprocess(&self, ppostprocessparameters: *const windows::Win32::System::Iis::POST_PROCESS_PARAMETERS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_HandlePostprocess(&self) -> windows_core::Result<windows::Win32::System::Iis::FTP_PROCESS_STATUS>;);
}

impl AsyncIFtpPreprocessProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_HandlePreprocess(&self, ppreprocessparameters: *const windows::Win32::System::Iis::PRE_PROCESS_PARAMETERS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_HandlePreprocess(&self) -> windows_core::Result<windows::Win32::System::Iis::FTP_PROCESS_STATUS>;);
}

impl AsyncIFtpRoleProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_IsUserInRole(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR, pszrole: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_IsUserInRole(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl AsyncIMSAdminBaseSinkW_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Begin_SinkNotify(&self, dwmdnumelements: u32, pcochangelist: *const windows::Win32::System::Iis::MD_CHANGE_OBJECT_W) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_SinkNotify(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Begin_ShutdownNotify(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finish_ShutdownNotify(&self) -> windows_core::Result<()>;);
}

impl IADMEXT_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumDcomCLSIDs(&self, pclsiddcom: *mut windows_core::GUID, dwenumindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Terminate(&self) -> windows_core::Result<()>;);
}

impl IFtpAuthenticationProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AuthenticateUser(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR, pszpassword: &windows_core::PCWSTR, ppszcanonicalusername: *mut windows_core::PWSTR, pfauthenticated: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IFtpAuthorizationProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetUserAccessPermission(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszvirtualpath: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Iis::FTP_ACCESS>;);
}

impl IFtpHomeDirectoryProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetUserHomeDirectoryData(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IFtpLogProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Log(&self, ploggingparameters: *const windows::Win32::System::Iis::LOGGING_PARAMETERS) -> windows_core::Result<()>;);
}

impl IFtpPostprocessProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn HandlePostprocess(&self, ppostprocessparameters: *const windows::Win32::System::Iis::POST_PROCESS_PARAMETERS) -> windows_core::Result<windows::Win32::System::Iis::FTP_PROCESS_STATUS>;);
}

impl IFtpPreprocessProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn HandlePreprocess(&self, ppreprocessparameters: *const windows::Win32::System::Iis::PRE_PROCESS_PARAMETERS) -> windows_core::Result<windows::Win32::System::Iis::FTP_PROCESS_STATUS>;);
}

impl IFtpProviderConstruct_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Construct(&self, configurationentries: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()>;);
}

impl IFtpRoleProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn IsUserInRole(&self, pszsessionid: &windows_core::PCWSTR, pszsitename: &windows_core::PCWSTR, pszusername: &windows_core::PCWSTR, pszrole: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
}

impl IMSAdminBase2W_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn BackupWithPasswd(&self, pszmdbackuplocation: &windows_core::PCWSTR, dwmdversion: u32, dwmdflags: u32, pszpasswd: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RestoreWithPasswd(&self, pszmdbackuplocation: &windows_core::PCWSTR, dwmdversion: u32, dwmdflags: u32, pszpasswd: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Export(&self, pszpasswd: &windows_core::PCWSTR, pszfilename: &windows_core::PCWSTR, pszsourcepath: &windows_core::PCWSTR, dwmdflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Import(&self, pszpasswd: &windows_core::PCWSTR, pszfilename: &windows_core::PCWSTR, pszsourcepath: &windows_core::PCWSTR, pszdestpath: &windows_core::PCWSTR, dwmdflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RestoreHistory(&self, pszmdhistorylocation: &windows_core::PCWSTR, dwmdmajorversion: u32, dwmdminorversion: u32, dwmdflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumHistory(&self, pszmdhistorylocation: windows_core::PWSTR, pdwmdmajorversion: *mut u32, pdwmdminorversion: *mut u32, pftmdhistorytime: *mut windows::Win32::Foundation::FILETIME, dwmdenumindex: u32) -> windows_core::Result<()>;);
}

impl IMSAdminBaseW_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AddKey(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteKey(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteChildKeys(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumKeys(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, pszmdname: windows_core::PWSTR, dwmdenumobjectindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyKey(&self, hmdsourcehandle: u32, pszmdsourcepath: &windows_core::PCWSTR, hmddesthandle: u32, pszmddestpath: &windows_core::PCWSTR, bmdoverwriteflag: windows_core::BOOL, bmdcopyflag: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RenameKey(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, pszmdnewname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetData(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, pmdrmddata: *mut windows::Win32::System::Iis::METADATA_RECORD) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetData(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, pmdrmddata: *mut windows::Win32::System::Iis::METADATA_RECORD, pdwmdrequireddatalen: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteData(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, dwmdidentifier: u32, dwmddatatype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumData(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, pmdrmddata: *mut windows::Win32::System::Iis::METADATA_RECORD, dwmdenumdataindex: u32, pdwmdrequireddatalen: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAllData(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, dwmdattributes: u32, dwmdusertype: u32, dwmddatatype: u32, pdwmdnumdataentries: *mut u32, pdwmddatasetnumber: *mut u32, dwmdbuffersize: u32, pbmdbuffer: *mut u8, pdwmdrequiredbuffersize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteAllData(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, dwmdusertype: u32, dwmddatatype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyData(&self, hmdsourcehandle: u32, pszmdsourcepath: &windows_core::PCWSTR, hmddesthandle: u32, pszmddestpath: &windows_core::PCWSTR, dwmdattributes: u32, dwmdusertype: u32, dwmddatatype: u32, bmdcopyflag: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDataPaths(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, dwmdidentifier: u32, dwmddatatype: u32, dwmdbuffersize: u32, pszbuffer: windows_core::PWSTR, pdwmdrequiredbuffersize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenKey(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, dwmdaccessrequested: u32, dwmdtimeout: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CloseKey(&self, hmdhandle: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ChangePermissions(&self, hmdhandle: u32, dwmdtimeout: u32, dwmdaccessrequested: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveData(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHandleInfo(&self, hmdhandle: u32) -> windows_core::Result<windows::Win32::System::Iis::METADATA_HANDLE_INFO>;);
    impl_com_contract_result_method!(fn GetSystemChangeNumber(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDataSetNumber(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetLastChangeTime(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, pftmdlastchangetime: *const windows::Win32::Foundation::FILETIME, blocaltime: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLastChangeTime(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, pftmdlastchangetime: *mut windows::Win32::Foundation::FILETIME, blocaltime: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KeyExchangePhase1(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KeyExchangePhase2(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Backup(&self, pszmdbackuplocation: &windows_core::PCWSTR, dwmdversion: u32, dwmdflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Restore(&self, pszmdbackuplocation: &windows_core::PCWSTR, dwmdversion: u32, dwmdflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumBackups(&self, pszmdbackuplocation: windows_core::PWSTR, pdwmdversion: *mut u32, pftmdbackuptime: *mut windows::Win32::Foundation::FILETIME, dwmdenumindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteBackup(&self, pszmdbackuplocation: &windows_core::PCWSTR, dwmdversion: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnmarshalInterface(&self) -> windows_core::Result<windows::Win32::System::Iis::IMSAdminBaseW>;);
    impl_com_contract_result_method!(fn GetServerGuid(&self) -> windows_core::Result<()>;);
}

impl IMSAdminBase3W_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetChildPaths(&self, hmdhandle: u32, pszmdpath: &windows_core::PCWSTR, cchmdbuffersize: u32, pszbuffer: windows_core::PWSTR, pcchmdrequiredbuffersize: *mut u32) -> windows_core::Result<()>;);
}

impl IMSAdminBaseSinkW_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SinkNotify(&self, dwmdnumelements: u32, pcochangelist: *const windows::Win32::System::Iis::MD_CHANGE_OBJECT_W) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShutdownNotify(&self) -> windows_core::Result<()>;);
}

impl IMSImpExpHelpW_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn EnumeratePathsInFile(&self, pszfilename: &windows_core::PCWSTR, pszkeytype: &windows_core::PCWSTR, dwmdbuffersize: u32, pszbuffer: windows_core::PWSTR, pdwmdrequiredbuffersize: *mut u32) -> windows_core::Result<()>;);
}

impl IFindSimilarResults_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetNextFileId(&self, numtraitsmatched: *mut u32, similarityfileid: *mut windows::Win32::Networking::RemoteDifferentialCompression::SimilarityFileId) -> windows_core::Result<()>;);
}

impl IRdcComparator_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Process(&self, endofinput: windows_core::BOOL, endofoutput: *mut windows_core::BOOL, inputbuffer: *mut windows::Win32::Networking::RemoteDifferentialCompression::RdcBufferPointer, outputbuffer: *mut windows::Win32::Networking::RemoteDifferentialCompression::RdcNeedPointer, rdc_errorcode: *mut windows::Win32::Networking::RemoteDifferentialCompression::RDC_ErrorCode) -> windows_core::Result<()>;);
}

impl IRdcFileReader_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetFileSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn Read(&self, offsetfilestart: u64, bytestoread: u32, bytesactuallyread: *mut u32, buffer: *mut u8, eof: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFilePosition(&self) -> windows_core::Result<u64>;);
}

impl IRdcFileWriter_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Write(&self, offsetfilestart: u64, bytestowrite: u32) -> windows_core::Result<u8>;);
    impl_com_contract_result_method!(fn Truncate(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteOnClose(&self) -> windows_core::Result<()>;);
}

impl IRdcGenerator_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetGeneratorParameters(&self, level: u32) -> windows_core::Result<IRdcGeneratorParameters>;);
    impl_com_contract_result_method!(fn Process(&self, endofinput: windows_core::BOOL, endofoutput: *mut windows_core::BOOL, inputbuffer: *mut windows::Win32::Networking::RemoteDifferentialCompression::RdcBufferPointer, depth: u32, outputbuffers: *mut *mut windows::Win32::Networking::RemoteDifferentialCompression::RdcBufferPointer, rdc_errorcode: *mut windows::Win32::Networking::RemoteDifferentialCompression::RDC_ErrorCode) -> windows_core::Result<()>;);
}

impl IRdcGeneratorFilterMaxParameters_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetHorizonSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetHorizonSize(&self, horizonsize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHashWindowSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetHashWindowSize(&self, hashwindowsize: u32) -> windows_core::Result<()>;);
}

impl IRdcGeneratorParameters_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetGeneratorParametersType(&self) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::GeneratorParametersType>;);
    impl_com_contract_result_method!(fn GetParametersVersion(&self, currentversion: *mut u32, minimumcompatibleappversion: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSerializeSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Serialize(&self, size: u32, parametersblob: *mut u8, byteswritten: *mut u32) -> windows_core::Result<()>;);
}

impl IRdcLibrary_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ComputeDefaultRecursionDepth(&self, filesize: u64) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CreateGeneratorParameters(&self, parameterstype: windows::Win32::Networking::RemoteDifferentialCompression::GeneratorParametersType, level: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::IRdcGeneratorParameters>;);
    impl_com_contract_result_method!(fn OpenGeneratorParameters(&self, size: u32, parametersblob: *const u8) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::IRdcGeneratorParameters>;);
    impl_com_contract_result_method!(fn CreateGenerator(&self, depth: u32, igeneratorparametersarray: *const Option<windows::Win32::Networking::RemoteDifferentialCompression::IRdcGeneratorParameters>) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::IRdcGenerator>;);
    impl_com_contract_result_method!(fn CreateComparator(&self, iseedsignaturesfile: windows_core::Ref<'_, windows::Win32::Networking::RemoteDifferentialCompression::IRdcFileReader>, comparatorbuffersize: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::IRdcComparator>;);
    impl_com_contract_result_method!(fn CreateSignatureReader(&self, ifilereader: windows_core::Ref<'_, windows::Win32::Networking::RemoteDifferentialCompression::IRdcFileReader>) -> windows_core::Result<IRdcSignatureReader>;);
    impl_com_contract_result_method!(fn GetRDCVersion(&self, currentversion: *mut u32, minimumcompatibleappversion: *mut u32) -> windows_core::Result<()>;);
}

impl IRdcSignatureReader_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ReadHeader(&self) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::RDC_ErrorCode>;);
    impl_com_contract_result_method!(fn ReadSignatures(&self, rdcsignaturepointer: *mut windows::Win32::Networking::RemoteDifferentialCompression::RdcSignaturePointer, endofoutput: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IRdcSimilarityGenerator_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn EnableSimilarity(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Results(&self) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::SimilarityData>;);
}

impl ISimilarity_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateTable(&self, path: &windows_core::PCWSTR, truncate: windows_core::BOOL, securitydescriptor: *const u8, recordsize: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::RdcCreatedTables>;);
    impl_com_contract_result_method!(fn CreateTableIndirect(&self, mapping: windows_core::Ref<'_, ISimilarityTraitsMapping>, fileidfile: windows_core::Ref<'_, windows::Win32::Networking::RemoteDifferentialCompression::IRdcFileWriter>, truncate: windows_core::BOOL, recordsize: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::RdcCreatedTables>;);
    impl_com_contract_result_method!(fn CloseTable(&self, isvalid: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Append(&self, similarityfileid: *const windows::Win32::Networking::RemoteDifferentialCompression::SimilarityFileId, similaritydata: *const windows::Win32::Networking::RemoteDifferentialCompression::SimilarityData) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindSimilarFileId(&self, similaritydata: *const windows::Win32::Networking::RemoteDifferentialCompression::SimilarityData, numberofmatchesrequired: u16, resultssize: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::IFindSimilarResults>;);
    impl_com_contract_result_method!(fn CopyAndSwap(&self, newsimilaritytables: windows_core::Ref<'_, windows::Win32::Networking::RemoteDifferentialCompression::ISimilarity>, reportprogress: windows_core::Ref<'_, ISimilarityReportProgress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRecordCount(&self) -> windows_core::Result<u32>;);
}

impl ISimilarityFileIdTable_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateTable(&self, path: &windows_core::PCWSTR, truncate: windows_core::BOOL, securitydescriptor: *const u8, recordsize: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::RdcCreatedTables>;);
    impl_com_contract_result_method!(fn CreateTableIndirect(&self, fileidfile: windows_core::Ref<'_, windows::Win32::Networking::RemoteDifferentialCompression::IRdcFileWriter>, truncate: windows_core::BOOL, recordsize: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::RdcCreatedTables>;);
    impl_com_contract_result_method!(fn CloseTable(&self, isvalid: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Append(&self, similarityfileid: *const windows::Win32::Networking::RemoteDifferentialCompression::SimilarityFileId) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Lookup(&self, similarityfileindex: u32, similarityfileid: *mut windows::Win32::Networking::RemoteDifferentialCompression::SimilarityFileId) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invalidate(&self, similarityfileindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRecordCount(&self) -> windows_core::Result<u32>;);
}

impl ISimilarityReportProgress_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ReportProgress(&self, percentcompleted: u32) -> windows_core::Result<()>;);
}

impl ISimilarityTableDumpState_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetNextData(&self, resultssize: u32, resultsused: *mut u32, eof: *mut windows_core::BOOL, results: *mut windows::Win32::Networking::RemoteDifferentialCompression::SimilarityDumpData) -> windows_core::Result<()>;);
}

impl ISimilarityTraitsMappedView_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Flush(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unmap(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Get(&self, index: u64, dirty: windows_core::BOOL, numelements: u32) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::SimilarityMappedViewInfo>;);
    impl_com_contract_default_method!(fn GetView(&self, mappedpagebegin: *mut *mut u8, mappedpageend: *mut *mut u8););
}

impl ISimilarityTraitsMapping_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn CloseMapping(&self););
    impl_com_contract_result_method!(fn SetFileSize(&self, filesize: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFileSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn OpenMapping(&self, accessmode: windows::Win32::Networking::RemoteDifferentialCompression::RdcMappingAccessMode, begin: u64, end: u64) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn ResizeMapping(&self, accessmode: windows::Win32::Networking::RemoteDifferentialCompression::RdcMappingAccessMode, begin: u64, end: u64) -> windows_core::Result<u64>;);
    impl_com_contract_default_method!(fn GetPageSize(&self, pagesize: *mut u32););
    impl_com_contract_result_method!(fn CreateView(&self, minimummappedpages: u32, accessmode: windows::Win32::Networking::RemoteDifferentialCompression::RdcMappingAccessMode) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::ISimilarityTraitsMappedView>;);
}

impl ISimilarityTraitsTable_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateTable(&self, path: &windows_core::PCWSTR, truncate: windows_core::BOOL, securitydescriptor: *const u8) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::RdcCreatedTables>;);
    impl_com_contract_result_method!(fn CreateTableIndirect(&self, mapping: windows_core::Ref<'_, windows::Win32::Networking::RemoteDifferentialCompression::ISimilarityTraitsMapping>, truncate: windows_core::BOOL) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::RdcCreatedTables>;);
    impl_com_contract_result_method!(fn CloseTable(&self, isvalid: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Append(&self, data: *const windows::Win32::Networking::RemoteDifferentialCompression::SimilarityData, fileindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindSimilarFileIndex(&self, similaritydata: *const windows::Win32::Networking::RemoteDifferentialCompression::SimilarityData, numberofmatchesrequired: u16, findsimilarfileindexresults: *mut windows::Win32::Networking::RemoteDifferentialCompression::FindSimilarFileIndexResults, resultssize: u32, resultsused: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginDump(&self) -> windows_core::Result<windows::Win32::Networking::RemoteDifferentialCompression::ISimilarityTableDumpState>;);
    impl_com_contract_result_method!(fn GetLastIndex(&self) -> windows_core::Result<u32>;);
}

impl ICertSrvSetup_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CAErrorId(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn CAErrorString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn InitializeDefaults(&self, bserver: windows::Win32::Foundation::VARIANT_BOOL, bclient: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCASetupProperty(&self, propertyid: windows::Win32::Security::Cryptography::CASetupProperty) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetCASetupProperty(&self, propertyid: windows::Win32::Security::Cryptography::CASetupProperty, ppropertyvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsPropertyEditable(&self, propertyid: windows::Win32::Security::Cryptography::CASetupProperty) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetSupportedCATypes(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetProviderNameList(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetKeyLengthList(&self, bstrprovidername: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetHashAlgorithmList(&self, bstrprovidername: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetPrivateKeyContainerList(&self, bstrprovidername: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetExistingCACertificates(&self) -> windows_core::Result<ICertSrvSetupKeyInformationCollection>;);
    impl_com_contract_result_method!(fn CAImportPFX(&self, bstrfilename: &windows_core::BSTR, bstrpasswd: &windows_core::BSTR, boverwriteexistingkey: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<ICertSrvSetupKeyInformation>;);
    impl_com_contract_result_method!(fn SetCADistinguishedName(&self, bstrcadn: &windows_core::BSTR, bignoreunicode: windows::Win32::Foundation::VARIANT_BOOL, boverwriteexistingkey: windows::Win32::Foundation::VARIANT_BOOL, boverwriteexistingcainds: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDatabaseInformation(&self, bstrdbdirectory: &windows_core::BSTR, bstrlogdirectory: &windows_core::BSTR, bstrsharedfolder: &windows_core::BSTR, bforceoverwrite: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetParentCAInformation(&self, bstrcaconfiguration: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetWebCAInformation(&self, bstrcaconfiguration: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Install(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PreUnInstall(&self, bclientonly: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PostUnInstall(&self) -> windows_core::Result<()>;);
}

impl ICertSrvSetupKeyInformation_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ProviderName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetProviderName(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetLength(&self, lval: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Existing(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetExisting(&self, bval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ContainerName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetContainerName(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HashAlgorithm(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetHashAlgorithm(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExistingCACertificate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetExistingCACertificate(&self, varval: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl ICertSrvSetupKeyInformationCollection_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Add(&self, pikeyinformation: windows_core::Ref<'_, windows::Win32::Security::Cryptography::ICertSrvSetupKeyInformation>) -> windows_core::Result<()>;);
}

impl ICertificateEnrollmentPolicyServerSetup_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ErrorString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn InitializeInstallDefaults(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, propertyid: windows::Win32::Security::Cryptography::CEPSetupProperty) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetProperty(&self, propertyid: windows::Win32::Security::Cryptography::CEPSetupProperty, ppropertyvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Install(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnInstall(&self, pauthkeybasedrenewal: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl ICertificateEnrollmentServerSetup_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ErrorString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn InitializeInstallDefaults(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, propertyid: windows::Win32::Security::Cryptography::CESSetupProperty) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetProperty(&self, propertyid: windows::Win32::Security::Cryptography::CESSetupProperty, ppropertyvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetApplicationPoolCredentials(&self, bstrusername: &windows_core::BSTR, bstrpassword: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Install(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnInstall(&self, pcaconfig: *const windows::Win32::System::Variant::VARIANT, pauthentication: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IMSCEPSetup_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn MSCEPErrorId(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn MSCEPErrorString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn InitializeDefaults(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMSCEPSetupProperty(&self, propertyid: windows::Win32::Security::Cryptography::MSCEPSetupProperty) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetMSCEPSetupProperty(&self, propertyid: windows::Win32::Security::Cryptography::MSCEPSetupProperty, ppropertyvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetAccountInformation(&self, bstrusername: &windows_core::BSTR, bstrpassword: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsMSCEPStoreEmpty(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetProviderNameList(&self, bexchange: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetKeyLengthList(&self, bexchange: windows::Win32::Foundation::VARIANT_BOOL, bstrprovidername: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Install(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PreUnInstall(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PostUnInstall(&self) -> windows_core::Result<()>;);
}

impl IMLOperatorAttributes_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetAttributeElementCount(&self, name: &windows_core::PCSTR, r#type: windows::Win32::AI::MachineLearning::WinML::MLOperatorAttributeType) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAttribute(&self, name: &windows_core::PCSTR, r#type: windows::Win32::AI::MachineLearning::WinML::MLOperatorAttributeType, elementcount: u32, elementbytesize: usize, value: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStringAttributeElementLength(&self, name: &windows_core::PCSTR, elementindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetStringAttributeElement(&self, name: &windows_core::PCSTR, elementindex: u32, attributeelementbytesize: u32, attributeelement: windows_core::PSTR) -> windows_core::Result<()>;);
}

impl IMLOperatorKernel_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Compute(&self, context: windows_core::Ref<'_, IMLOperatorKernelContext>) -> windows_core::Result<()>;);
}

impl IMLOperatorKernelContext_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetInputTensor(&self, inputindex: u32) -> windows_core::Result<IMLOperatorTensor>;);
    impl_com_contract_result_method!(fn GetOutputTensor(&self, outputindex: u32, dimensioncount: u32, dimensionsizes: *const u32) -> windows_core::Result<IMLOperatorTensor>;);
    impl_com_contract_result_method!(fn GetOutputTensor2(&self, outputindex: u32) -> windows_core::Result<IMLOperatorTensor>;);
    impl_com_contract_result_method!(fn AllocateTemporaryData(&self, size: usize) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_default_method!(fn GetExecutionInterface(&self, executionobject: windows_core::OutRef<'_, windows_core::IUnknown>););
}

impl IMLOperatorKernelCreationContext_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn GetInputCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetOutputCount(&self) -> u32;);
    impl_com_contract_default_method!(fn IsInputValid(&self, inputindex: u32) -> bool;);
    impl_com_contract_default_method!(fn IsOutputValid(&self, outputindex: u32) -> bool;);
    impl_com_contract_result_method!(fn GetInputEdgeDescription(&self, inputindex: u32) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::MLOperatorEdgeDescription>;);
    impl_com_contract_result_method!(fn GetOutputEdgeDescription(&self, outputindex: u32) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::MLOperatorEdgeDescription>;);
    impl_com_contract_default_method!(fn HasTensorShapeDescription(&self) -> bool;);
    impl_com_contract_result_method!(fn GetTensorShapeDescription(&self) -> windows_core::Result<IMLOperatorTensorShapeDescription>;);
    impl_com_contract_default_method!(fn GetExecutionInterface(&self, executionobject: windows_core::OutRef<'_, windows_core::IUnknown>););
}

impl IMLOperatorKernelFactory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateKernel(&self, context: windows_core::Ref<'_, windows::Win32::AI::MachineLearning::WinML::IMLOperatorKernelCreationContext>) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::IMLOperatorKernel>;);
}

impl IMLOperatorRegistry_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterOperatorSetSchema(&self, operatorsetid: *const windows::Win32::AI::MachineLearning::WinML::MLOperatorSetId, baselineversion: i32, schema: *const *const windows::Win32::AI::MachineLearning::WinML::MLOperatorSchemaDescription, schemacount: u32, typeinferrer: windows_core::Ref<'_, IMLOperatorTypeInferrer>, shapeinferrer: windows_core::Ref<'_, IMLOperatorShapeInferrer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterOperatorKernel(&self, operatorkernel: *const windows::Win32::AI::MachineLearning::WinML::MLOperatorKernelDescription, operatorkernelfactory: windows_core::Ref<'_, windows::Win32::AI::MachineLearning::WinML::IMLOperatorKernelFactory>, shapeinferrer: windows_core::Ref<'_, IMLOperatorShapeInferrer>) -> windows_core::Result<()>;);
}

impl IMLOperatorShapeInferenceContext_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn GetInputCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetOutputCount(&self) -> u32;);
    impl_com_contract_default_method!(fn IsInputValid(&self, inputindex: u32) -> bool;);
    impl_com_contract_default_method!(fn IsOutputValid(&self, outputindex: u32) -> bool;);
    impl_com_contract_result_method!(fn GetInputEdgeDescription(&self, inputindex: u32) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::MLOperatorEdgeDescription>;);
    impl_com_contract_result_method!(fn GetInputTensorDimensionCount(&self, inputindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetInputTensorShape(&self, inputindex: u32, dimensioncount: u32, dimensions: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOutputTensorShape(&self, outputindex: u32, dimensioncount: u32, dimensions: *const u32) -> windows_core::Result<()>;);
}

impl IMLOperatorShapeInferrer_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn InferOutputShapes(&self, context: windows_core::Ref<'_, windows::Win32::AI::MachineLearning::WinML::IMLOperatorShapeInferenceContext>) -> windows_core::Result<()>;);
}

impl IMLOperatorTensor_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn GetDimensionCount(&self) -> u32;);
    impl_com_contract_result_method!(fn GetShape(&self, dimensioncount: u32, dimensions: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn GetTensorDataType(&self) -> windows::Win32::AI::MachineLearning::WinML::MLOperatorTensorDataType;);
    impl_com_contract_default_method!(fn IsCpuData(&self) -> bool;);
    impl_com_contract_default_method!(fn IsDataInterface(&self) -> bool;);
    impl_com_contract_default_method!(fn GetData(&self) -> *mut core::ffi::c_void;);
    impl_com_contract_default_method!(fn GetDataInterface(&self, datainterface: windows_core::OutRef<'_, windows_core::IUnknown>););
}

impl IMLOperatorTensorShapeDescription_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetInputTensorDimensionCount(&self, inputindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetInputTensorShape(&self, inputindex: u32, dimensioncount: u32, dimensions: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn HasOutputShapeDescription(&self) -> bool;);
    impl_com_contract_result_method!(fn GetOutputTensorDimensionCount(&self, outputindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetOutputTensorShape(&self, outputindex: u32, dimensioncount: u32, dimensions: *mut u32) -> windows_core::Result<()>;);
}

impl IMLOperatorTypeInferenceContext_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn GetInputCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetOutputCount(&self) -> u32;);
    impl_com_contract_default_method!(fn IsInputValid(&self, inputindex: u32) -> bool;);
    impl_com_contract_default_method!(fn IsOutputValid(&self, outputindex: u32) -> bool;);
    impl_com_contract_result_method!(fn GetInputEdgeDescription(&self, inputindex: u32) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::MLOperatorEdgeDescription>;);
    impl_com_contract_result_method!(fn SetOutputEdgeDescription(&self, outputindex: u32, edgedescription: *const windows::Win32::AI::MachineLearning::WinML::MLOperatorEdgeDescription) -> windows_core::Result<()>;);
}

impl IMLOperatorTypeInferrer_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn InferOutputTypes(&self, context: windows_core::Ref<'_, windows::Win32::AI::MachineLearning::WinML::IMLOperatorTypeInferenceContext>) -> windows_core::Result<()>;);
}

impl IWinMLEvaluationContext_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn BindValue(&self, pdescriptor: *const windows::Win32::AI::MachineLearning::WinML::WINML_BINDING_DESC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetValueByName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<*mut windows::Win32::AI::MachineLearning::WinML::WINML_BINDING_DESC>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
}

impl IWinMLModel_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDescription(&self) -> windows_core::Result<*mut windows::Win32::AI::MachineLearning::WinML::WINML_MODEL_DESC>;);
    impl_com_contract_result_method!(fn EnumerateMetadata(&self, index: u32, pkey: *mut windows_core::PCWSTR, pvalue: *mut windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumerateModelInputs(&self, index: u32) -> windows_core::Result<*mut windows::Win32::AI::MachineLearning::WinML::WINML_VARIABLE_DESC>;);
    impl_com_contract_result_method!(fn EnumerateModelOutputs(&self, index: u32) -> windows_core::Result<*mut windows::Win32::AI::MachineLearning::WinML::WINML_VARIABLE_DESC>;);
}

impl IWinMLRuntime_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn LoadModel(&self, path: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::IWinMLModel>;);
    impl_com_contract_result_method!(fn CreateEvaluationContext(&self, device: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Device>) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::IWinMLEvaluationContext>;);
    impl_com_contract_result_method!(fn EvaluateModel(&self, pcontext: windows_core::Ref<'_, windows::Win32::AI::MachineLearning::WinML::IWinMLEvaluationContext>) -> windows_core::Result<()>;);
}

impl IWinMLRuntimeFactory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateRuntime(&self, runtimetype: windows::Win32::AI::MachineLearning::WinML::WINML_RUNTIME_TYPE) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::IWinMLRuntime>;);
}

impl IITDatabase_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Open(&self, lpszhost: &windows_core::PCWSTR, lpszmoniker: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateObject(&self, rclsid: *const windows_core::GUID, pdwobjinstance: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObject(&self, dwobjinstance: u32, riid: *const windows_core::GUID, ppvobj: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObjectPersistence(&self, lpwszobject: &windows_core::PCWSTR, dwobjinstance: u32, ppvpersistence: *mut *mut core::ffi::c_void, fstream: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IITPropList_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Set(&self, propid: u32, lpszwstring: &windows_core::PCWSTR, dwoperation: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Set2(&self, propid: u32, lpvdata: *mut core::ffi::c_void, cbdata: u32, dwoperation: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Set3(&self, propid: u32, dwdata: u32, dwoperation: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Add(&self, prop: *mut windows::Win32::Data::HtmlHelp::CProperty) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Get(&self, propid: u32, property: *mut windows::Win32::Data::HtmlHelp::CProperty) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPersist(&self, fpersist: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPersist2(&self, propid: u32, fpersist: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFirst(&self, property: *mut windows::Win32::Data::HtmlHelp::CProperty) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNext(&self, property: *mut windows::Win32::Data::HtmlHelp::CProperty) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropCount(&self, cprop: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveHeader(&self, lpvdata: *mut core::ffi::c_void, dwhdrsize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveData(&self, lpvheader: *mut core::ffi::c_void, dwhdrsize: u32, lpvdata: *mut core::ffi::c_void, dwbufsize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHeaderSize(&self, dwhdrsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDataSize(&self, lpvheader: *mut core::ffi::c_void, dwhdrsize: u32, dwdatasize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveDataToStream(&self, lpvheader: *mut core::ffi::c_void, dwhdrsize: u32, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadFromMem(&self, lpvdata: *mut core::ffi::c_void, dwbufsize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveToMem(&self, lpvdata: *mut core::ffi::c_void, dwbufsize: u32) -> windows_core::Result<()>;);
}

impl IPersistStreamInit_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn IsDirty(&self) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn Load(&self, pstm: windows_core::Ref<'_, IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Save(&self, pstm: windows_core::Ref<'_, IStream>, fcleardirty: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSizeMax(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn InitNew(&self) -> windows_core::Result<()>;);
}

impl IITResultSet_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetColumnPriority(&self, lcolumnindex: i32, columnpriority: windows::Win32::Data::HtmlHelp::PRIORITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetColumnHeap(&self, lcolumnindex: i32, lpvheap: *mut core::ffi::c_void, pfncolheapfree: windows::Win32::Data::HtmlHelp::PFNCOLHEAPFREE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetKeyProp(&self, propid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Add(&self, propid: u32, dwdefaultdata: u32, priority: windows::Win32::Data::HtmlHelp::PRIORITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Add2(&self, propid: u32, lpszwdefault: &windows_core::PCWSTR, priority: windows::Win32::Data::HtmlHelp::PRIORITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Add3(&self, propid: u32, lpvdefaultdata: *mut core::ffi::c_void, cbdata: u32, priority: windows::Win32::Data::HtmlHelp::PRIORITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Add4(&self, lpvhdr: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Append(&self, lpvhdr: *mut core::ffi::c_void, lpvdata: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Set(&self, lrowindex: i32, lcolumnindex: i32, lpvdata: *mut core::ffi::c_void, cbdata: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Set2(&self, lrowindex: i32, lcolumnindex: i32, lpwstr: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Set3(&self, lrowindex: i32, lcolumnindex: i32, dwdata: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Set4(&self, lrowindex: i32, lpvhdr: *mut core::ffi::c_void, lpvdata: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Copy(&self, prscopy: windows_core::Ref<'_, windows::Win32::Data::HtmlHelp::IITResultSet>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AppendRows(&self, pressrc: windows_core::Ref<'_, windows::Win32::Data::HtmlHelp::IITResultSet>, lrowsrcfirst: i32, csrcrows: i32, lrowfirstdest: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Get(&self, lrowindex: i32, lcolumnindex: i32, prop: *mut windows::Win32::Data::HtmlHelp::CProperty) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetKeyProp(&self, keypropid: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetColumnPriority(&self, lcolumnindex: i32, columnpriority: *mut windows::Win32::Data::HtmlHelp::PRIORITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRowCount(&self, lnumberofrows: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetColumnCount(&self, lnumberofcolumns: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetColumn(&self, lcolumnindex: i32, propid: *mut u32, dwtype: *mut u32, lpvdefaultvalue: *mut *mut core::ffi::c_void, cbsize: *mut u32, columnpriority: *mut windows::Win32::Data::HtmlHelp::PRIORITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetColumn2(&self, lcolumnindex: i32, propid: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetColumnFromPropID(&self, propid: u32, lcolumnindex: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearRows(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Free(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsCompleted(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Pause(&self, fpause: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRowStatus(&self, lrowfirst: i32, crows: i32, lprowstatus: *mut windows::Win32::Data::HtmlHelp::ROWSTATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetColumnStatus(&self, lpcolstatus: *mut windows::Win32::Data::HtmlHelp::COLUMNSTATUS) -> windows_core::Result<()>;);
}

impl IStemSink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn PutAltWord(&self, pwcinbuf: &windows_core::PCWSTR, cwc: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PutWord(&self, pwcinbuf: &windows_core::PCWSTR, cwc: u32) -> windows_core::Result<()>;);
}

impl IStemmerConfig_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetLocaleInfo(&self, dwcodepageid: u32, lcid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocaleInfo(&self, pdwcodepageid: *mut u32, plcid: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetControlInfo(&self, grfstemflags: u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetControlInfo(&self, pgrfstemflags: *mut u32, pdwreserved: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadExternalStemmerData(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, dwextdatatype: u32) -> windows_core::Result<()>;);
}

impl IWordBreakerConfig_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetLocaleInfo(&self, dwcodepageid: u32, lcid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocaleInfo(&self, pdwcodepageid: *mut u32, plcid: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetBreakWordType(&self, dwbreakwordtype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBreakWordType(&self, pdwbreakwordtype: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetControlInfo(&self, grfbreakflags: u32, dwreserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetControlInfo(&self, pgrfbreakflags: *mut u32, pdwreserved: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadExternalBreakerData(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, dwextdatatype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetWordStemmer(&self, rclsid: *const windows_core::GUID, pstemmer: windows_core::Ref<'_, windows::Win32::System::Search::IStemmer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetWordStemmer(&self) -> windows_core::Result<windows::Win32::System::Search::IStemmer>;);
}

impl IEnumNetworkConnections_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT>;);
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<INetworkConnection>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::IEnumNetworkConnections>;);
}

impl IEnumNetworks_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT>;);
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<INetwork>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::IEnumNetworks>;);
}

impl INetwork_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetName(&self, sznetworknewname: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetDescription(&self, szdescription: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNetworkId(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetDomainType(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::NLM_DOMAIN_TYPE>;);
    impl_com_contract_result_method!(fn GetNetworkConnections(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::IEnumNetworkConnections>;);
    impl_com_contract_result_method!(fn GetTimeCreatedAndConnected(&self, pdwlowdatetimecreated: *mut u32, pdwhighdatetimecreated: *mut u32, pdwlowdatetimeconnected: *mut u32, pdwhighdatetimeconnected: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsConnectedToInternet(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsConnected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetConnectivity(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::NLM_CONNECTIVITY>;);
    impl_com_contract_result_method!(fn GetCategory(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::NLM_NETWORK_CATEGORY>;);
    impl_com_contract_result_method!(fn SetCategory(&self, newcategory: windows::Win32::Networking::NetworkListManager::NLM_NETWORK_CATEGORY) -> windows_core::Result<()>;);
}

impl INetwork2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn IsDomainAuthenticatedBy(&self, domainauthenticationkind: windows::Win32::Networking::NetworkListManager::NLM_DOMAIN_AUTHENTICATION_KIND) -> windows_core::Result<windows_core::BOOL>;);
}

impl INetworkConnection_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetNetwork(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::INetwork>;);
    impl_com_contract_result_method!(fn IsConnectedToInternet(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsConnected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetConnectivity(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::NLM_CONNECTIVITY>;);
    impl_com_contract_result_method!(fn GetConnectionId(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetAdapterId(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetDomainType(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::NLM_DOMAIN_TYPE>;);
}

impl INetworkConnection2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn IsDomainAuthenticatedBy(&self, domainauthenticationkind: windows::Win32::Networking::NetworkListManager::NLM_DOMAIN_AUTHENTICATION_KIND) -> windows_core::Result<windows_core::BOOL>;);
}

impl INetworkConnectionCost_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCost(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDataPlanStatus(&self, pdataplanstatus: *mut windows::Win32::Networking::NetworkListManager::NLM_DATAPLAN_STATUS) -> windows_core::Result<()>;);
}

impl INetworkConnectionCostEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ConnectionCostChanged(&self, connectionid: &windows_core::GUID, newcost: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectionDataPlanStatusChanged(&self, connectionid: &windows_core::GUID) -> windows_core::Result<()>;);
}

impl INetworkConnectionEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn NetworkConnectionConnectivityChanged(&self, connectionid: &windows_core::GUID, newconnectivity: windows::Win32::Networking::NetworkListManager::NLM_CONNECTIVITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NetworkConnectionPropertyChanged(&self, connectionid: &windows_core::GUID, flags: windows::Win32::Networking::NetworkListManager::NLM_CONNECTION_PROPERTY_CHANGE) -> windows_core::Result<()>;);
}

impl INetworkCostManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCost(&self, pcost: *mut u32, pdestipaddr: *const windows::Win32::Networking::NetworkListManager::NLM_SOCKADDR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDataPlanStatus(&self, pdataplanstatus: *mut windows::Win32::Networking::NetworkListManager::NLM_DATAPLAN_STATUS, pdestipaddr: *const windows::Win32::Networking::NetworkListManager::NLM_SOCKADDR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDestinationAddresses(&self, length: u32, pdestipaddrlist: *const windows::Win32::Networking::NetworkListManager::NLM_SOCKADDR, bappend: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
}

impl INetworkCostManagerEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CostChanged(&self, newcost: u32, pdestaddr: *const windows::Win32::Networking::NetworkListManager::NLM_SOCKADDR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DataPlanStatusChanged(&self, pdestaddr: *const windows::Win32::Networking::NetworkListManager::NLM_SOCKADDR) -> windows_core::Result<()>;);
}

impl INetworkEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn NetworkAdded(&self, networkid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NetworkDeleted(&self, networkid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NetworkConnectivityChanged(&self, networkid: &windows_core::GUID, newconnectivity: windows::Win32::Networking::NetworkListManager::NLM_CONNECTIVITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NetworkPropertyChanged(&self, networkid: &windows_core::GUID, flags: windows::Win32::Networking::NetworkListManager::NLM_NETWORK_PROPERTY_CHANGE) -> windows_core::Result<()>;);
}

impl INetworkListManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetNetworks(&self, flags: windows::Win32::Networking::NetworkListManager::NLM_ENUM_NETWORK) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::IEnumNetworks>;);
    impl_com_contract_result_method!(fn GetNetwork(&self, gdnetworkid: &windows_core::GUID) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::INetwork>;);
    impl_com_contract_result_method!(fn GetNetworkConnections(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::IEnumNetworkConnections>;);
    impl_com_contract_result_method!(fn GetNetworkConnection(&self, gdnetworkconnectionid: &windows_core::GUID) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::INetworkConnection>;);
    impl_com_contract_result_method!(fn IsConnectedToInternet(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsConnected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetConnectivity(&self) -> windows_core::Result<windows::Win32::Networking::NetworkListManager::NLM_CONNECTIVITY>;);
    impl_com_contract_result_method!(fn SetSimulatedProfileInfo(&self, psimulatedinfo: *const windows::Win32::Networking::NetworkListManager::NLM_SIMULATED_PROFILE_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearSimulatedProfileInfo(&self) -> windows_core::Result<()>;);
}

impl INetworkListManagerEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ConnectivityChanged(&self, newconnectivity: windows::Win32::Networking::NetworkListManager::NLM_CONNECTIVITY) -> windows_core::Result<()>;);
}

impl IDot11AdHocInterface_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDeviceSignature(&self, psignature: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFriendlyName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn IsDot11d(&self, pf11d: *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsAdHocCapable(&self, pfadhoccapable: *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsRadioOn(&self, pfisradioon: *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetActiveNetwork(&self) -> windows_core::Result<IDot11AdHocNetwork>;);
    impl_com_contract_result_method!(fn GetIEnumSecuritySettings(&self) -> windows_core::Result<IEnumDot11AdHocSecuritySettings>;);
    impl_com_contract_result_method!(fn GetIEnumDot11AdHocNetworks(&self, pfilterguid: *const windows_core::GUID) -> windows_core::Result<IEnumDot11AdHocNetworks>;);
    impl_com_contract_result_method!(fn GetStatus(&self, pstate: *mut windows::Win32::NetworkManagement::WiFi::DOT11_ADHOC_NETWORK_CONNECTION_STATUS) -> windows_core::Result<()>;);
}

impl IDot11AdHocInterfaceNotificationSink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnConnectionStatusChange(&self, estatus: windows::Win32::NetworkManagement::WiFi::DOT11_ADHOC_NETWORK_CONNECTION_STATUS) -> windows_core::Result<()>;);
}

impl IDot11AdHocManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateNetwork(&self, name: &windows_core::PCWSTR, password: &windows_core::PCWSTR, geographicalid: i32, pinterface: windows_core::Ref<'_, windows::Win32::NetworkManagement::WiFi::IDot11AdHocInterface>, psecurity: windows_core::Ref<'_, IDot11AdHocSecuritySettings>, pcontextguid: *const windows_core::GUID) -> windows_core::Result<IDot11AdHocNetwork>;);
    impl_com_contract_result_method!(fn CommitCreatedNetwork(&self, piadhoc: windows_core::Ref<'_, IDot11AdHocNetwork>, fsaveprofile: bool, fmakesavedprofileuserspecific: bool) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIEnumDot11AdHocNetworks(&self, pcontextguid: *const windows_core::GUID) -> windows_core::Result<IEnumDot11AdHocNetworks>;);
    impl_com_contract_result_method!(fn GetIEnumDot11AdHocInterfaces(&self) -> windows_core::Result<IEnumDot11AdHocInterfaces>;);
    impl_com_contract_result_method!(fn GetNetwork(&self, networksignature: *const windows_core::GUID) -> windows_core::Result<IDot11AdHocNetwork>;);
}

impl IDot11AdHocManagerNotificationSink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnNetworkAdd(&self, piadhocnetwork: windows_core::Ref<'_, IDot11AdHocNetwork>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnNetworkRemove(&self, signature: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnInterfaceAdd(&self, piadhocinterface: windows_core::Ref<'_, windows::Win32::NetworkManagement::WiFi::IDot11AdHocInterface>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnInterfaceRemove(&self, signature: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IDot11AdHocNetwork_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetStatus(&self, estatus: *mut windows::Win32::NetworkManagement::WiFi::DOT11_ADHOC_NETWORK_CONNECTION_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSSID(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn HasProfile(&self, pf11d: *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProfileName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn DeleteProfile(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSignalQuality(&self, pustrengthvalue: *mut u32, pustrengthmax: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSecuritySetting(&self) -> windows_core::Result<IDot11AdHocSecuritySettings>;);
    impl_com_contract_result_method!(fn GetContextGuid(&self, pcontextguid: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSignature(&self, psignature: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInterface(&self) -> windows_core::Result<windows::Win32::NetworkManagement::WiFi::IDot11AdHocInterface>;);
    impl_com_contract_result_method!(fn Connect(&self, passphrase: &windows_core::PCWSTR, geographicalid: i32, fsaveprofile: bool, fmakesavedprofileuserspecific: bool) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Disconnect(&self) -> windows_core::Result<()>;);
}

impl IDot11AdHocNetworkNotificationSink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnStatusChange(&self, estatus: windows::Win32::NetworkManagement::WiFi::DOT11_ADHOC_NETWORK_CONNECTION_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnConnectFail(&self, efailreason: windows::Win32::NetworkManagement::WiFi::DOT11_ADHOC_CONNECT_FAIL_REASON) -> windows_core::Result<()>;);
}

impl IDot11AdHocSecuritySettings_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDot11AuthAlgorithm(&self, pauth: *mut windows::Win32::NetworkManagement::WiFi::DOT11_ADHOC_AUTH_ALGORITHM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDot11CipherAlgorithm(&self, pcipher: *mut windows::Win32::NetworkManagement::WiFi::DOT11_ADHOC_CIPHER_ALGORITHM) -> windows_core::Result<()>;);
}

impl IEnumDot11AdHocInterfaces_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<windows::Win32::NetworkManagement::WiFi::IDot11AdHocInterface>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::NetworkManagement::WiFi::IEnumDot11AdHocInterfaces>;);
}

impl IEnumDot11AdHocNetworks_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<windows::Win32::NetworkManagement::WiFi::IDot11AdHocNetwork>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::NetworkManagement::WiFi::IEnumDot11AdHocNetworks>;);
}

impl IEnumDot11AdHocSecuritySettings_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<windows::Win32::NetworkManagement::WiFi::IDot11AdHocSecuritySettings>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::NetworkManagement::WiFi::IEnumDot11AdHocSecuritySettings>;);
}

impl ISdo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetPropertyInfo(&self, id: i32) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn GetProperty(&self, id: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn PutProperty(&self, id: i32, pvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResetProperty(&self, id: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Apply(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Restore(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
}

impl ISdoCollection_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Add(&self, bstrname: &windows_core::BSTR, ppitem: windows_core::OutRef<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, pitem: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reload(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsNameUnique(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Item(&self, name: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
}

impl ISdoDictionaryOld_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn EnumAttributes(&self, id: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetAttributeInfo(&self, id: windows::Win32::NetworkManagement::NetworkPolicyServer::ATTRIBUTEID, pinfoids: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn EnumAttributeValues(&self, id: windows::Win32::NetworkManagement::NetworkPolicyServer::ATTRIBUTEID, pvalueids: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn CreateAttribute(&self, id: windows::Win32::NetworkManagement::NetworkPolicyServer::ATTRIBUTEID) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn GetAttributeID(&self, bstrattributename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::NetworkManagement::NetworkPolicyServer::ATTRIBUTEID>;);
}

impl ISdoMachine_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Attach(&self, bstrcomputername: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDictionarySDO(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn GetServiceSDO(&self, edatastore: windows::Win32::NetworkManagement::NetworkPolicyServer::IASDATASTORE, bstrservicename: &windows_core::BSTR) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn GetUserSDO(&self, edatastore: windows::Win32::NetworkManagement::NetworkPolicyServer::IASDATASTORE, bstrusername: &windows_core::BSTR) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn GetOSType(&self) -> windows_core::Result<windows::Win32::NetworkManagement::NetworkPolicyServer::IASOSTYPE>;);
    impl_com_contract_result_method!(fn GetDomainType(&self) -> windows_core::Result<windows::Win32::NetworkManagement::NetworkPolicyServer::IASDOMAINTYPE>;);
    impl_com_contract_result_method!(fn IsDirectoryAvailable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetAttachedComputer(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetSDOSchema(&self) -> windows_core::Result<windows_core::IUnknown>;);
}

impl ISdoMachine2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetTemplatesSDO(&self, bstrservicename: &windows_core::BSTR) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn EnableTemplates(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SyncConfigAgainstTemplates(&self, bstrservicename: &windows_core::BSTR, ppconfigroot: windows_core::OutRef<'_, windows_core::IUnknown>, pptemplatesroot: windows_core::OutRef<'_, windows_core::IUnknown>, bforcedsync: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ImportRemoteTemplates(&self, plocaltemplatesroot: windows_core::Ref<'_, windows_core::IUnknown>, bstrremotemachinename: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reload(&self) -> windows_core::Result<()>;);
}

impl ISdoServiceControl_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn StartService(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StopService(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetServiceStatus(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ResetService(&self) -> windows_core::Result<()>;);
}

impl ITemplateSdo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AddToCollection(&self, bstrname: &windows_core::BSTR, pcollection: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, ppitem: windows_core::OutRef<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddToSdo(&self, bstrname: &windows_core::BSTR, psdotarget: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, ppitem: windows_core::OutRef<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddToSdoAsProperty(&self, psdotarget: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, id: i32) -> windows_core::Result<()>;);
}

impl ICallFrame_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetInfo(&self, pinfo: *mut windows::Win32::System::Com::CallObj::CALLFRAMEINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIIDAndMethod(&self, piid: *mut windows_core::GUID, pimethod: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNames(&self, pwszinterface: *mut windows_core::PWSTR, pwszmethod: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn GetStackLocation(&self) -> *mut core::ffi::c_void;);
    impl_com_contract_default_method!(fn SetStackLocation(&self, pvstack: *const core::ffi::c_void););
    impl_com_contract_default_method!(fn SetReturnValue(&self, hr: windows_core::HRESULT););
    impl_com_contract_result_method!(fn GetReturnValue(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetParamInfo(&self, iparam: u32) -> windows_core::Result<windows::Win32::System::Com::CallObj::CALLFRAMEPARAMINFO>;);
    impl_com_contract_result_method!(fn SetParam(&self, iparam: u32, pvar: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetParam(&self, iparam: u32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Copy(&self, copycontrol: windows::Win32::System::Com::CallObj::CALLFRAME_COPY, pwalker: windows_core::Ref<'_, ICallFrameWalker>) -> windows_core::Result<windows::Win32::System::Com::CallObj::ICallFrame>;);
    impl_com_contract_result_method!(fn Free(&self, pframeargsdest: windows_core::Ref<'_, windows::Win32::System::Com::CallObj::ICallFrame>, pwalkerdestfree: windows_core::Ref<'_, ICallFrameWalker>, pwalkercopy: windows_core::Ref<'_, ICallFrameWalker>, freeflags: u32, pwalkerfree: windows_core::Ref<'_, ICallFrameWalker>, nullflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FreeParam(&self, iparam: u32, freeflags: u32, pwalkerfree: windows_core::Ref<'_, ICallFrameWalker>, nullflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WalkFrame(&self, walkwhat: u32, pwalker: windows_core::Ref<'_, ICallFrameWalker>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMarshalSizeMax(&self, pmshlcontext: *const windows::Win32::System::Com::CallObj::CALLFRAME_MARSHALCONTEXT, mshlflags: windows::Win32::System::Com::MSHLFLAGS) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Marshal(&self, pmshlcontext: *const windows::Win32::System::Com::CallObj::CALLFRAME_MARSHALCONTEXT, mshlflags: windows::Win32::System::Com::MSHLFLAGS, pbuffer: *const core::ffi::c_void, cbbuffer: u32, pcbbufferused: *mut u32, pdatarep: *mut u32, prpcflags: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unmarshal(&self, pbuffer: *const core::ffi::c_void, cbbuffer: u32, datarep: u32, pcontext: *const windows::Win32::System::Com::CallObj::CALLFRAME_MARSHALCONTEXT) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn ReleaseMarshalData(&self, pbuffer: *const core::ffi::c_void, cbbuffer: u32, ibfirstrelease: u32, datarep: u32, pcontext: *const windows::Win32::System::Com::CallObj::CALLFRAME_MARSHALCONTEXT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, pvreceiver: *const core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ICallFrameEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnCall(&self, pframe: windows_core::Ref<'_, windows::Win32::System::Com::CallObj::ICallFrame>) -> windows_core::Result<()>;);
}

impl ICallFrameWalker_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnWalkInterface(&self, iid: *const windows_core::GUID, ppvinterface: *const *const core::ffi::c_void, fin: windows_core::BOOL, fout: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl ICallIndirect_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CallIndirect(&self, phrreturn: *mut windows_core::HRESULT, imethod: u32, pvargs: *const core::ffi::c_void, cbargs: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMethodInfo(&self, imethod: u32, pinfo: *mut windows::Win32::System::Com::CallObj::CALLFRAMEINFO, pwszmethod: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStackSize(&self, imethod: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetIID(&self, piid: *mut windows_core::GUID, pfderivesfromidispatch: *mut windows_core::BOOL, pcmethod: *mut u32, pwszinterface: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
}

impl ICallInterceptor_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterSink(&self, psink: windows_core::Ref<'_, windows::Win32::System::Com::CallObj::ICallFrameEvents>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRegisteredSink(&self) -> windows_core::Result<windows::Win32::System::Com::CallObj::ICallFrameEvents>;);
}

impl ICallUnmarshal_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Unmarshal(&self, imethod: u32, pbuffer: *const core::ffi::c_void, cbbuffer: u32, fforcebuffercopy: windows_core::BOOL, datarep: u32, pcontext: *const windows::Win32::System::Com::CallObj::CALLFRAME_MARSHALCONTEXT, pcbunmarshalled: *mut u32, ppframe: windows_core::OutRef<'_, windows::Win32::System::Com::CallObj::ICallFrame>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseMarshalData(&self, imethod: u32, pbuffer: *const core::ffi::c_void, cbbuffer: u32, ibfirstrelease: u32, datarep: u32, pcontext: *const windows::Win32::System::Com::CallObj::CALLFRAME_MARSHALCONTEXT) -> windows_core::Result<()>;);
}

impl IInterfaceRelated_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetIID(&self, iid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIID(&self) -> windows_core::Result<windows_core::GUID>;);
}

impl ICameraUIControl_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Show(&self, pwindow: windows_core::Ref<'_, windows_core::IUnknown>, mode: windows::Win32::System::WindowsProgramming::CameraUIControlMode, selectionmode: windows::Win32::System::WindowsProgramming::CameraUIControlLinearSelectionMode, capturemode: windows::Win32::System::WindowsProgramming::CameraUIControlCaptureMode, photoformat: windows::Win32::System::WindowsProgramming::CameraUIControlPhotoFormat, videoformat: windows::Win32::System::WindowsProgramming::CameraUIControlVideoFormat, bhasclosebutton: windows_core::BOOL, peventcallback: windows_core::Ref<'_, ICameraUIControlEventCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Suspend(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Resume(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCurrentViewType(&self) -> windows_core::Result<windows::Win32::System::WindowsProgramming::CameraUIControlViewType>;);
    impl_com_contract_result_method!(fn GetActiveItem(&self, pbstractiveitempath: *mut windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSelectedItems(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY>;);
    impl_com_contract_result_method!(fn RemoveCapturedItem(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl ICameraUIControlEventCallback_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn OnStartupComplete(&self););
    impl_com_contract_default_method!(fn OnSuspendComplete(&self););
    impl_com_contract_default_method!(fn OnItemCaptured(&self, pszpath: &windows_core::PCWSTR););
    impl_com_contract_default_method!(fn OnItemDeleted(&self, pszpath: &windows_core::PCWSTR););
    impl_com_contract_default_method!(fn OnClosed(&self););
}

impl IClipServiceNotificationHelper_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ShowToast(&self, titletext: &windows_core::BSTR, bodytext: &windows_core::BSTR, packagename: &windows_core::BSTR, appid: &windows_core::BSTR, launchcommand: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IContainerActivationHelper_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CanActivateClientVM(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IDefaultBrowserSyncSettings_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn IsEnabled(&self) -> windows_core::BOOL;);
}

impl IDeleteBrowsingHistory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn DeleteBrowsingHistory(&self, dwflags: u32) -> windows_core::Result<()>;);
}

impl IEditionUpgradeBroker_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn InitializeParentWindow(&self, parenthandle: windows::Win32::System::Ole::OLE_HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateOperatingSystem(&self, parameter: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowProductKeyUI(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CanUpgrade(&self) -> windows_core::Result<()>;);
}

impl IEditionUpgradeHelper_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CanUpgrade(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn UpdateOperatingSystem(&self, contentid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowProductKeyUI(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOsProductContentId(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetGenuineLocalStatus(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IFClipNotificationHelper_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ShowSystemDialog(&self, titletext: &windows_core::BSTR, bodytext: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IWindowsLockModeHelper_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetSMode(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IDMLBindingTable_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn BindInputs(&self, bindingcount: u32, bindings: *const windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_DESC););
    impl_com_contract_default_method!(fn BindOutputs(&self, bindingcount: u32, bindings: *const windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_DESC););
    impl_com_contract_default_method!(fn BindTemporaryResource(&self, binding: *const windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_DESC););
    impl_com_contract_default_method!(fn BindPersistentResource(&self, binding: *const windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_DESC););
    impl_com_contract_result_method!(fn Reset(&self, desc: *const windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_TABLE_DESC) -> windows_core::Result<()>;);
}

impl IDMLDeviceChild_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDevice(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDMLObject_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetPrivateData(&self, guid: *const windows_core::GUID, datasize: *mut u32, data: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPrivateData(&self, guid: *const windows_core::GUID, datasize: u32, data: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPrivateDataInterface(&self, guid: *const windows_core::GUID, data: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IDMLCommandRecorder_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn RecordDispatch(&self, commandlist: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandList>, dispatchable: windows_core::Ref<'_, IDMLDispatchable>, bindings: windows_core::Ref<'_, windows::Win32::AI::MachineLearning::DirectML::IDMLBindingTable>););
}

impl IDMLDebugDevice_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn SetMuteDebugOutput(&self, mute: windows_core::BOOL););
}

impl IDMLDevice_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CheckFeatureSupport(&self, feature: windows::Win32::AI::MachineLearning::DirectML::DML_FEATURE, featurequerydatasize: u32, featurequerydata: *const core::ffi::c_void, featuresupportdatasize: u32, featuresupportdata: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateOperator(&self, desc: *const windows::Win32::AI::MachineLearning::DirectML::DML_OPERATOR_DESC, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CompileOperator(&self, op: windows_core::Ref<'_, IDMLOperator>, flags: windows::Win32::AI::MachineLearning::DirectML::DML_EXECUTION_FLAGS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateOperatorInitializer(&self, operatorcount: u32, operators: *const Option<windows::Win32::AI::MachineLearning::DirectML::IDMLCompiledOperator>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateCommandRecorder(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateBindingTable(&self, desc: *const windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_TABLE_DESC, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Evict(&self, count: u32, ppobjects: *const Option<IDMLPageable>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MakeResident(&self, count: u32, ppobjects: *const Option<IDMLPageable>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceRemovedReason(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetParentDevice(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDMLDevice1_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CompileGraph(&self, desc: *const windows::Win32::AI::MachineLearning::DirectML::DML_GRAPH_DESC, flags: windows::Win32::AI::MachineLearning::DirectML::DML_EXECUTION_FLAGS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDMLDispatchable_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn GetBindingProperties(&self) -> windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_PROPERTIES;);
}

impl IDMLPageable_Impl for SystemNetworkContractMock_Impl {
}

impl IDMLOperatorInitializer_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self, operatorcount: u32, operators: *const Option<windows::Win32::AI::MachineLearning::DirectML::IDMLCompiledOperator>) -> windows_core::Result<()>;);
}

impl IDebugExtendedProperty_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetExtendedPropertyInfo(&self, dwfieldspec: u32, nradix: u32, pextendedpropertyinfo: *mut windows::Win32::System::Diagnostics::Debug::ExtendedDebugPropertyInfo) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumExtendedMembers(&self, dwfieldspec: u32, nradix: u32) -> windows_core::Result<IEnumDebugExtendedPropertyInfo>;);
}

impl IDebugProperty_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetPropertyInfo(&self, dwfieldspec: u32, nradix: u32, ppropertyinfo: *mut windows::Win32::System::Diagnostics::Debug::DebugPropertyInfo) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetExtendedInfo(&self, cinfos: u32, rgguidextendedinfo: *const windows_core::GUID, rgvar: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetValueAsString(&self, pszvalue: &windows_core::PCWSTR, nradix: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumMembers(&self, dwfieldspec: u32, nradix: u32, refiid: *const windows_core::GUID) -> windows_core::Result<IEnumDebugPropertyInfo>;);
    impl_com_contract_result_method!(fn GetParent(&self) -> windows_core::Result<windows::Win32::System::Diagnostics::Debug::IDebugProperty>;);
}

impl IDebugPropertyEnumType_All_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IEnumDebugExtendedPropertyInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgextendedpropertyinfo: *mut windows::Win32::System::Diagnostics::Debug::ExtendedDebugPropertyInfo, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::System::Diagnostics::Debug::IEnumDebugExtendedPropertyInfo>;);
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
}

impl IEnumDebugPropertyInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, pi: *mut windows::Win32::System::Diagnostics::Debug::DebugPropertyInfo, pceltsfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::System::Diagnostics::Debug::IEnumDebugPropertyInfo>;);
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
}

impl IObjectSafety_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetInterfaceSafetyOptions(&self, riid: *const windows_core::GUID, pdwsupportedoptions: *mut u32, pdwenabledoptions: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetInterfaceSafetyOptions(&self, riid: *const windows_core::GUID, dwoptionsetmask: u32, dwenabledoptions: u32) -> windows_core::Result<()>;);
}

impl IPerPropertyBrowsing2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetDisplayString(&self, dispid: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn MapPropertyToPage(&self, dispid: i32) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetPredefinedStrings(&self, dispid: i32, pcastrings: *mut windows::Win32::System::Ole::CALPOLESTR, pcacookies: *mut windows::Win32::System::Ole::CADWORD) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPredefinedValue(&self, dispid: i32, dwcookie: u32) -> windows_core::Result<()>;);
}

impl ITraceEvent_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<windows::Win32::System::Diagnostics::Etw::ITraceEvent>;);
    impl_com_contract_result_method!(fn GetUserContext(&self) -> windows_core::Result<*mut core::ffi::c_void>;);
    impl_com_contract_result_method!(fn GetEventRecord(&self) -> windows_core::Result<*mut windows::Win32::System::Diagnostics::Etw::EVENT_RECORD>;);
    impl_com_contract_result_method!(fn SetPayload(&self, payload: *const u8, payloadsize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventDescriptor(&self, eventdescriptor: *const windows::Win32::System::Diagnostics::Etw::EVENT_DESCRIPTOR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProcessId(&self, processid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProcessorIndex(&self, processorindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetThreadId(&self, threadid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetThreadTimes(&self, kerneltime: u32, usertime: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActivityId(&self, activityid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetTimeStamp(&self, timestamp: *const i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProviderId(&self, providerid: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl ITraceEventCallback_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnBeginProcessTrace(&self, headerevent: windows_core::Ref<'_, windows::Win32::System::Diagnostics::Etw::ITraceEvent>, relogger: windows_core::Ref<'_, ITraceRelogger>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnFinalizeProcessTrace(&self, relogger: windows_core::Ref<'_, ITraceRelogger>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnEvent(&self, event: windows_core::Ref<'_, windows::Win32::System::Diagnostics::Etw::ITraceEvent>, relogger: windows_core::Ref<'_, ITraceRelogger>) -> windows_core::Result<()>;);
}

impl ITraceRelogger_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AddLogfileTraceStream(&self, logfilename: &windows_core::BSTR, usercontext: *const core::ffi::c_void) -> windows_core::Result<windows::Win32::System::Diagnostics::Etw::RELOGSTREAM_HANDLE>;);
    impl_com_contract_result_method!(fn AddRealtimeTraceStream(&self, loggername: &windows_core::BSTR, usercontext: *const core::ffi::c_void) -> windows_core::Result<windows::Win32::System::Diagnostics::Etw::RELOGSTREAM_HANDLE>;);
    impl_com_contract_result_method!(fn RegisterCallback(&self, callback: windows_core::Ref<'_, windows::Win32::System::Diagnostics::Etw::ITraceEventCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Inject(&self, event: windows_core::Ref<'_, windows::Win32::System::Diagnostics::Etw::ITraceEvent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEventInstance(&self, tracehandle: &windows::Win32::System::Diagnostics::Etw::RELOGSTREAM_HANDLE, flags: u32) -> windows_core::Result<windows::Win32::System::Diagnostics::Etw::ITraceEvent>;);
    impl_com_contract_result_method!(fn ProcessTrace(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOutputFilename(&self, logfilename: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompressionMode(&self, compressionmode: bool) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
}

impl INetDiagExtensibleHelper_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ResolveAttributes(&self, celt: u32, rgkeyattributes: *const windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HELPER_ATTRIBUTE, pcelt: *mut u32, prgmatchvalues: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HELPER_ATTRIBUTE) -> windows_core::Result<()>;);
}

impl INetDiagHelper_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, celt: u32, rgattributes: *const windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HELPER_ATTRIBUTE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDiagnosticsInfo(&self) -> windows_core::Result<*mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::DiagnosticsInfo>;);
    impl_com_contract_result_method!(fn GetKeyAttributes(&self, pcelt: *mut u32, pprgattributes: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HELPER_ATTRIBUTE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LowHealth(&self, pwszinstancedescription: &windows_core::PCWSTR, ppwszdescription: *mut windows_core::PWSTR, pdeferredtime: *mut i32, pstatus: *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::DIAGNOSIS_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HighUtilization(&self, pwszinstancedescription: &windows_core::PCWSTR, ppwszdescription: *mut windows_core::PWSTR, pdeferredtime: *mut i32, pstatus: *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::DIAGNOSIS_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLowerHypotheses(&self, pcelt: *mut u32, pprghypotheses: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HYPOTHESIS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDownStreamHypotheses(&self, pcelt: *mut u32, pprghypotheses: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HYPOTHESIS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHigherHypotheses(&self, pcelt: *mut u32, pprghypotheses: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HYPOTHESIS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUpStreamHypotheses(&self, pcelt: *mut u32, pprghypotheses: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HYPOTHESIS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Repair(&self, pinfo: *const windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::RepairInfo, pdeferredtime: *mut i32, pstatus: *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::REPAIR_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Validate(&self, problem: windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::PROBLEM_TYPE, pdeferredtime: *mut i32, pstatus: *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::REPAIR_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRepairInfo(&self, problem: windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::PROBLEM_TYPE, pcelt: *mut u32, ppinfo: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::RepairInfo) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLifeTime(&self) -> windows_core::Result<windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::LIFE_TIME>;);
    impl_com_contract_result_method!(fn SetLifeTime(&self, lifetime: &windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::LIFE_TIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCacheTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME>;);
    impl_com_contract_result_method!(fn GetAttributes(&self, pcelt: *mut u32, pprgattributes: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HELPER_ATTRIBUTE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cleanup(&self) -> windows_core::Result<()>;);
}

impl INetDiagHelperEx_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ReconfirmLowHealth(&self, celt: u32, presults: *const windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HypothesisResult, ppwszupdateddescription: *mut windows_core::PWSTR, pupdatedstatus: *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::DIAGNOSIS_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetUtilities(&self, putilities: windows_core::Ref<'_, INetDiagHelperUtilFactory>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReproduceFailure(&self) -> windows_core::Result<()>;);
}

impl INetDiagHelperInfo_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetAttributeInfo(&self, pcelt: *mut u32, pprgattributeinfos: *mut *mut windows::Win32::NetworkManagement::NetworkDiagnosticsFramework::HelperAttributeInfo) -> windows_core::Result<()>;);
}

impl INetDiagHelperUtilFactory_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn CreateUtilityInstance(&self, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IWinHttpRequest_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetProxy(&self, proxysetting: i32, proxyserver: &windows::Win32::System::Variant::VARIANT, bypasslist: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCredentials(&self, username: &windows_core::BSTR, password: &windows_core::BSTR, flags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Open(&self, method: &windows_core::BSTR, url: &windows_core::BSTR, r#async: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRequestHeader(&self, header: &windows_core::BSTR, value: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetResponseHeader(&self, header: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetAllResponseHeaders(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Send(&self, body: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Status(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn StatusText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ResponseText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ResponseBody(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn ResponseStream(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn get_Option(&self, option: windows::Win32::Networking::WinHttp::WinHttpRequestOption) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn put_Option(&self, option: windows::Win32::Networking::WinHttp::WinHttpRequestOption, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WaitForResponse(&self, timeout: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Abort(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetTimeouts(&self, resolvetimeout: i32, connecttimeout: i32, sendtimeout: i32, receivetimeout: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClientCertificate(&self, clientcertificate: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetAutoLogonPolicy(&self, autologonpolicy: windows::Win32::Networking::WinHttp::WinHttpRequestAutoLogonPolicy) -> windows_core::Result<()>;);
}

impl IWinHttpRequestEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_default_method!(fn OnResponseStart(&self, status: i32, contenttype: &windows_core::BSTR););
    impl_com_contract_default_method!(fn OnResponseDataAvailable(&self, data: *const *const windows::Win32::System::Com::SAFEARRAY););
    impl_com_contract_default_method!(fn OnResponseFinished(&self););
    impl_com_contract_default_method!(fn OnError(&self, errornumber: i32, errordescription: &windows_core::BSTR););
}

impl IAccountingProviderConfig_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pszmachinename: &windows_core::PCWSTR) -> windows_core::Result<usize>;);
    impl_com_contract_result_method!(fn Uninitialize(&self, uconnectionparam: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Configure(&self, uconnectionparam: usize, hwnd: windows::Win32::Foundation::HWND, dwflags: u32, ureserved1: usize, ureserved2: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Activate(&self, uconnectionparam: usize, ureserved1: usize, ureserved2: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Deactivate(&self, uconnectionparam: usize, ureserved1: usize, ureserved2: usize) -> windows_core::Result<()>;);
}

impl IAuthenticationProviderConfig_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pszmachinename: &windows_core::PCWSTR) -> windows_core::Result<usize>;);
    impl_com_contract_result_method!(fn Uninitialize(&self, uconnectionparam: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Configure(&self, uconnectionparam: usize, hwnd: windows::Win32::Foundation::HWND, dwflags: u32, ureserved1: usize, ureserved2: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Activate(&self, uconnectionparam: usize, ureserved1: usize, ureserved2: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Deactivate(&self, uconnectionparam: usize, ureserved1: usize, ureserved2: usize) -> windows_core::Result<()>;);
}

impl IEAPProviderConfig_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pszmachinename: &windows_core::PCWSTR, dweaptypeid: u32) -> windows_core::Result<usize>;);
    impl_com_contract_result_method!(fn Uninitialize(&self, dweaptypeid: u32, uconnectionparam: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ServerInvokeConfigUI(&self, dweaptypeid: u32, uconnectionparam: usize, hwnd: windows::Win32::Foundation::HWND, ureserved1: usize, ureserved2: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RouterInvokeConfigUI(&self, dweaptypeid: u32, uconnectionparam: usize, hwndparent: windows::Win32::Foundation::HWND, dwflags: u32, pconnectiondatain: *const u8, dwsizeofconnectiondatain: u32, ppconnectiondataout: *mut *mut u8, pdwsizeofconnectiondataout: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RouterInvokeCredentialsUI(&self, dweaptypeid: u32, uconnectionparam: usize, hwndparent: windows::Win32::Foundation::HWND, dwflags: u32, pconnectiondatain: *const u8, dwsizeofconnectiondatain: u32, puserdatain: *const u8, dwsizeofuserdatain: u32, ppuserdataout: *mut *mut u8, pdwsizeofuserdataout: *mut u32) -> windows_core::Result<()>;);
}

impl IEAPProviderConfig2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ServerInvokeConfigUI2(&self, dweaptypeid: u32, uconnectionparam: usize, hwnd: windows::Win32::Foundation::HWND, pconfigdatain: *const u8, dwsizeofconfigdatain: u32, ppconfigdataout: *mut *mut u8, pdwsizeofconfigdataout: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGlobalConfig(&self, dweaptypeid: u32, ppconfigdataout: *mut *mut u8, pdwsizeofconfigdataout: *mut u32) -> windows_core::Result<()>;);
}

impl IEAPProviderConfig3_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ServerInvokeCertificateConfigUI(&self, dweaptypeid: u32, uconnectionparam: usize, hwnd: windows::Win32::Foundation::HWND, pconfigdatain: *const u8, dwsizeofconfigdatain: u32, ppconfigdataout: *mut *mut u8, pdwsizeofconfigdataout: *mut u32, ureserved: usize) -> windows_core::Result<()>;);
}

impl IRouterProtocolConfig_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AddProtocol(&self, pszmachinename: &windows_core::PCWSTR, dwtransportid: u32, dwprotocolid: u32, hwnd: windows::Win32::Foundation::HWND, dwflags: u32, prouter: windows_core::Ref<'_, windows_core::IUnknown>, ureserved1: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveProtocol(&self, pszmachinename: &windows_core::PCWSTR, dwtransportid: u32, dwprotocolid: u32, hwnd: windows::Win32::Foundation::HWND, dwflags: u32, prouter: windows_core::Ref<'_, windows_core::IUnknown>, ureserved1: usize) -> windows_core::Result<()>;);
}

impl ISensLogon_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Logon(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Logoff(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartShell(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisplayLock(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisplayUnlock(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartScreenSaver(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StopScreenSaver(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl ISensLogon2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Logon(&self, bstrusername: &windows_core::BSTR, dwsessionid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Logoff(&self, bstrusername: &windows_core::BSTR, dwsessionid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SessionDisconnect(&self, bstrusername: &windows_core::BSTR, dwsessionid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SessionReconnect(&self, bstrusername: &windows_core::BSTR, dwsessionid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PostShell(&self, bstrusername: &windows_core::BSTR, dwsessionid: u32) -> windows_core::Result<()>;);
}

impl ISensNetwork_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ConnectionMade(&self, bstrconnection: &windows_core::BSTR, ultype: u32, lpqocinfo: *const windows::Win32::System::EventNotificationService::SENS_QOCINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectionMadeNoQOCInfo(&self, bstrconnection: &windows_core::BSTR, ultype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectionLost(&self, bstrconnection: &windows_core::BSTR, ultype: windows::Win32::System::EventNotificationService::SENS_CONNECTION_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DestinationReachable(&self, bstrdestination: &windows_core::BSTR, bstrconnection: &windows_core::BSTR, ultype: u32, lpqocinfo: *const windows::Win32::System::EventNotificationService::SENS_QOCINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DestinationReachableNoQOCInfo(&self, bstrdestination: &windows_core::BSTR, bstrconnection: &windows_core::BSTR, ultype: u32) -> windows_core::Result<()>;);
}

impl ISensOnNow_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnACPower(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnBatteryPower(&self, dwbatterylifepercent: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BatteryLow(&self, dwbatterylifepercent: u32) -> windows_core::Result<()>;);
}

impl IWSCDefaultProduct_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetDefaultProduct(&self, etype: windows::Win32::System::SecurityCenter::SECURITY_PRODUCT_TYPE, pguid: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IWSCProductList_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, provider: &windows::Win32::System::SecurityCenter::WSC_SECURITY_PROVIDER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn get_Item(&self, index: u32) -> windows_core::Result<IWscProduct>;);
}

impl IWscProduct_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ProductName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ProductState(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_PRODUCT_STATE>;);
    impl_com_contract_result_method!(fn SignatureStatus(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_SIGNATURE_STATUS>;);
    impl_com_contract_result_method!(fn RemediationPath(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ProductStateTimestamp(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ProductGuid(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ProductIsDefault(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IWscProduct2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AntivirusScanSubstatus(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_PRODUCT_SUBSTATUS>;);
    impl_com_contract_result_method!(fn AntivirusSettingsSubstatus(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_PRODUCT_SUBSTATUS>;);
    impl_com_contract_result_method!(fn AntivirusProtectionUpdateSubstatus(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_PRODUCT_SUBSTATUS>;);
    impl_com_contract_result_method!(fn FirewallDomainProfileSubstatus(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_PRODUCT_SUBSTATUS>;);
    impl_com_contract_result_method!(fn FirewallPrivateProfileSubstatus(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_PRODUCT_SUBSTATUS>;);
    impl_com_contract_result_method!(fn FirewallPublicProfileSubstatus(&self) -> windows_core::Result<windows::Win32::System::SecurityCenter::WSC_SECURITY_PRODUCT_SUBSTATUS>;);
}

impl IWscProduct3_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn AntivirusDaysUntilExpired(&self) -> windows_core::Result<u32>;);
}

impl IWPCGamesSettings_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn IsBlocked(&self, guidappid: &windows_core::GUID) -> windows_core::Result<u32>;);
}

impl IWPCSettings_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn IsLoggingRequired(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetLastSettingsChangeTime(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME>;);
    impl_com_contract_result_method!(fn GetRestrictions(&self) -> windows_core::Result<windows::Win32::System::ParentalControls::WPCFLAG_RESTRICTION>;);
}

impl IWPCProviderConfig_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetUserSummary(&self, bstrsid: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Configure(&self, hwnd: windows::Win32::Foundation::HWND, bstrsid: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestOverride(&self, hwnd: windows::Win32::Foundation::HWND, bstrpath: &windows_core::BSTR, dwflags: &windows::Win32::System::ParentalControls::WPCFLAG_RESTRICTION) -> windows_core::Result<()>;);
}

impl IWPCProviderState_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Enable(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Disable(&self) -> windows_core::Result<()>;);
}

impl IWPCProviderSupport_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<windows_core::GUID>;);
}

impl IWPCWebSettings_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetSettings(&self) -> windows_core::Result<windows::Win32::System::ParentalControls::WPCFLAG_WEB_SETTING>;);
    impl_com_contract_result_method!(fn RequestURLOverride(&self, hwnd: windows::Win32::Foundation::HWND, pcszurl: &windows_core::PCWSTR, curls: u32, ppcszsuburls: *const windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
}

impl IWindowsParentalControls_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetGamesSettings(&self, pcszsid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::ParentalControls::IWPCGamesSettings>;);
}

impl IWindowsParentalControlsCore_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetVisibility(&self) -> windows_core::Result<windows::Win32::System::ParentalControls::WPCFLAG_VISIBILITY>;);
    impl_com_contract_result_method!(fn GetUserSettings(&self, pcszsid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::ParentalControls::IWPCSettings>;);
    impl_com_contract_result_method!(fn GetWebSettings(&self, pcszsid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::ParentalControls::IWPCWebSettings>;);
    impl_com_contract_result_method!(fn GetWebFilterInfo(&self, pguidid: *mut windows_core::GUID, ppszname: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
}

impl IDialBranding_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pwzconnectoid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBitmap(&self, dwindex: u32) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP>;);
}

impl IDialEngine_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pwzconnectoid: &windows_core::PCWSTR, pides: windows_core::Ref<'_, IDialEventSink>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, pwzproperty: &windows_core::PCWSTR, pwzvalue: &windows_core::PCWSTR, dwbufsize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperty(&self, pwzproperty: &windows_core::PCWSTR, pwzvalue: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Dial(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HangUp(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConnectedState(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetConnectHandle(&self) -> windows_core::Result<usize>;);
}

impl IDialEventSink_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn OnEvent(&self, dwevent: u32, dwstatus: u32) -> windows_core::Result<()>;);
}

impl IProofOfPossessionCookieInfoManager_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCookieInfoForUri(&self, uri: &windows_core::PCWSTR, cookieinfocount: *mut u32, cookieinfo: *mut *mut windows::Win32::Networking::WinInet::ProofOfPossessionCookieInfo) -> windows_core::Result<()>;);
}

impl IProofOfPossessionCookieInfoManager2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetCookieInfoWithUriForAccount(&self, webaccount: windows_core::Ref<'_, windows_core::IInspectable>, uri: &windows_core::PCWSTR, cookieinfocount: *mut u32, cookieinfo: *mut *mut windows::Win32::Networking::WinInet::ProofOfPossessionCookieInfo) -> windows_core::Result<()>;);
}

impl IWCNConnectNotify_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn ConnectSucceeded(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectFailed(&self, hrfailure: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IWCNDevice_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetPassword(&self, r#type: windows::Win32::NetworkManagement::WindowsConnectNow::WCN_PASSWORD_TYPE, dwpasswordlength: u32, pbpassword: *const u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Connect(&self, pnotify: windows_core::Ref<'_, windows::Win32::NetworkManagement::WindowsConnectNow::IWCNConnectNotify>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAttribute(&self, attributetype: windows::Win32::NetworkManagement::WindowsConnectNow::WCN_ATTRIBUTE_TYPE, dwmaxbuffersize: u32, pbbuffer: *mut u8, pdwbufferused: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIntegerAttribute(&self, attributetype: windows::Win32::NetworkManagement::WindowsConnectNow::WCN_ATTRIBUTE_TYPE) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetStringAttribute(&self, attributetype: windows::Win32::NetworkManagement::WindowsConnectNow::WCN_ATTRIBUTE_TYPE, cchmaxstring: u32, wszstring: windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNetworkProfile(&self, cchmaxstringlength: u32, wszprofile: windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetNetworkProfile(&self, pszprofilexml: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetVendorExtension(&self, pvendorextspec: *const windows::Win32::NetworkManagement::WindowsConnectNow::WCN_VENDOR_EXTENSION_SPEC, dwmaxbuffersize: u32, pbbuffer: *mut u8, pdwbufferused: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetVendorExtension(&self, pvendorextspec: *const windows::Win32::NetworkManagement::WindowsConnectNow::WCN_VENDOR_EXTENSION_SPEC, cbbuffer: u32, pbbuffer: *const u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unadvise(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetNFCPasswordParams(&self, r#type: windows::Win32::NetworkManagement::WindowsConnectNow::WCN_PASSWORD_TYPE, dwoobpasswordid: u32, dwpasswordlength: u32, pbpassword: *const u8, dwremotepublickeyhashlength: u32, pbremotepublickeyhash: *const u8, dwdhkeybloblength: u32, pbdhkeyblob: *const u8) -> windows_core::Result<()>;);
}

impl IAmsiStream_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetAttribute(&self, attribute: windows::Win32::System::Antimalware::AMSI_ATTRIBUTE, datasize: u32, data: *mut u8, retdata: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Read(&self, position: u64, size: u32, buffer: *mut u8, readsize: *mut u32) -> windows_core::Result<()>;);
}

impl IAntimalware_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Scan(&self, stream: windows_core::Ref<'_, windows::Win32::System::Antimalware::IAmsiStream>, result: *mut windows::Win32::System::Antimalware::AMSI_RESULT, provider: windows_core::OutRef<'_, IAntimalwareProvider>) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn CloseSession(&self, session: u64););
}

impl IAntimalware2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Notify(&self, buffer: *const core::ffi::c_void, length: u32, contentname: &windows_core::PCWSTR, appname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Antimalware::AMSI_RESULT>;);
}

impl IAntimalwareProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Scan(&self, stream: windows_core::Ref<'_, windows::Win32::System::Antimalware::IAmsiStream>) -> windows_core::Result<windows::Win32::System::Antimalware::AMSI_RESULT>;);
    impl_com_contract_default_method!(fn CloseSession(&self, session: u64););
    impl_com_contract_result_method!(fn DisplayName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAntimalwareProvider2_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn Notify(&self, buffer: *const core::ffi::c_void, length: u32, contentname: &windows_core::PCWSTR, appname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Antimalware::AMSI_RESULT>;);
}

impl IAntimalwareUacProvider_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn UacScan(&self, context: *const windows::Win32::System::Antimalware::AMSI_UAC_REQUEST_CONTEXT) -> windows_core::Result<windows::Win32::System::Antimalware::AMSI_RESULT>;);
    impl_com_contract_result_method!(fn DisplayName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IRtwqAsyncCallback_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetParameters(&self, pdwflags: *mut u32, pdwqueue: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, pasyncresult: windows_core::Ref<'_, IRtwqAsyncResult>) -> windows_core::Result<()>;);
}

impl IRtwqAsyncResult_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn GetState(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn GetStatus(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStatus(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObject(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_default_method!(fn GetStateNoAddRef(&self) -> Option<windows_core::IUnknown>;);
}

impl IRtwqPlatformEvents_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn InitializationComplete(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShutdownStart(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShutdownComplete(&self) -> windows_core::Result<()>;);
}

impl IChannelCredentials_Impl for SystemNetworkContractMock_Impl {
    impl_com_contract_result_method!(fn SetWindowsCredential(&self, domain: &windows_core::BSTR, username: &windows_core::BSTR, password: &windows_core::BSTR, impersonationlevel: i32, allowntlm: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetUserNameCredential(&self, username: &windows_core::BSTR, password: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClientCertificateFromStore(&self, storelocation: &windows_core::BSTR, storename: &windows_core::BSTR, findyype: &windows_core::BSTR, findvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClientCertificateFromStoreByName(&self, subjectname: &windows_core::BSTR, storelocation: &windows_core::BSTR, storename: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClientCertificateFromFile(&self, filename: &windows_core::BSTR, password: &windows_core::BSTR, keystorageflags: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDefaultServiceCertificateFromStore(&self, storelocation: &windows_core::BSTR, storename: &windows_core::BSTR, findtype: &windows_core::BSTR, findvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDefaultServiceCertificateFromStoreByName(&self, subjectname: &windows_core::BSTR, storelocation: &windows_core::BSTR, storename: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDefaultServiceCertificateFromFile(&self, filename: &windows_core::BSTR, password: &windows_core::BSTR, keystorageflags: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetServiceCertificateAuthentication(&self, storelocation: &windows_core::BSTR, revocationmode: &windows_core::BSTR, certificatevalidationmode: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetIssuedToken(&self, localissueraddres: &windows_core::BSTR, localissuerbindingtype: &windows_core::BSTR, localissuerbinding: &windows_core::BSTR) -> windows_core::Result<()>;);
}

#[test]
fn system_network_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(SystemNetworkContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IComprehensiveSpellCheckProvider>();
            let _ = (interface.vtable().ComprehensiveCheck)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCodePage>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumRfc1766>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumScript>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSpellingError>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangCodePages>();
            let _ = (interface.vtable().GetCharCodePages)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStrCodePages)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CodePageToCodePages)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CodePagesToCodePage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangConvertCharset>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceCodePage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDestinationCodePage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoConversion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DoConversionToUnicode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DoConversionFromUnicode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangFontLink>();
            let _ = (interface.vtable().GetFontCodePages)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MapFont)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetFontMapping)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMLangFontLink2>();
            let _ = (interface.vtable().GetFontCodePages)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetFontMapping)(interface.as_raw());
            let _ = (interface.vtable().MapFont)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFontUnicodeRanges)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScriptFontInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CodePageToScriptID)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangLineBreakConsole>();
            let _ = (interface.vtable().BreakLineML)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BreakLineW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BreakLineA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangString>();
            let _ = (interface.vtable().Sync)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMLStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMLStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangStringAStr>();
            let _ = (interface.vtable().SetAStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStrBufA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStrBufA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockAStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockAStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLocale)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocale)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangStringBufA>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LockBuf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockBuf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Insert)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangStringBufW>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LockBuf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockBuf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Insert)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLangStringWStr>();
            let _ = (interface.vtable().SetWStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStrBufW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStrBufW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockWStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockWStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLocale)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocale)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultiLanguage>();
            let _ = (interface.vtable().GetNumberOfCodePageInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodePageInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFamilyCodePage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumCodePages)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCharsetInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsConvertible)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringToUnicode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringFromUnicode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringReset)(interface.as_raw());
            let _ = (interface.vtable().GetRfc1766FromLcid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLcidFromRfc1766)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumRfc1766)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRfc1766Info)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateConvertCharset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultiLanguage2>();
            let _ = (interface.vtable().GetNumberOfCodePageInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodePageInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFamilyCodePage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumCodePages)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCharsetInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsConvertible)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringToUnicode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringFromUnicode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringReset)(interface.as_raw());
            let _ = (interface.vtable().GetRfc1766FromLcid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLcidFromRfc1766)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumRfc1766)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRfc1766Info)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateConvertCharset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringInIStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringToUnicodeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertStringFromUnicodeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DetectCodepageInIStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DetectInputCodepage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ValidateCodePage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodePageDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsCodePageInstallable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMimeDBSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOfScripts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumScripts)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ValidateCodePageEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultiLanguage3>();
            let _ = (interface.vtable().DetectOutboundCodePage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DetectOutboundCodePageInIStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOptionDescription>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Heading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Labels)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpellCheckProvider>();
            let _ = (interface.vtable().LanguageTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Check)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Suggest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOptionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOptionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OptionIds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalizedName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptionDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeWordlist)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpellCheckProviderFactory>();
            let _ = (interface.vtable().SupportedLanguages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSpellCheckProvider)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpellChecker>();
            let _ = (interface.vtable().LanguageTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Check)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Suggest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ignore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoCorrect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOptionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OptionIds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalizedName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().add_SpellCheckerChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().remove_SpellCheckerChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptionDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ComprehensiveCheck)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpellChecker2>();
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpellCheckerChangedEventHandler>();
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpellCheckerFactory>();
            let _ = (interface.vtable().SupportedLanguages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSpellChecker)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpellingError>();
            let _ = (interface.vtable().StartIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CorrectiveAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Replacement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserDictionariesRegistrar>();
            let _ = (interface.vtable().RegisterUserDictionary)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterUserDictionary)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IABContainer>();
            let _ = (interface.vtable().CreateEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyEntries)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteEntries)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPIContainer>();
            let _ = (interface.vtable().GetContentsTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHierarchyTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSearchCriteria)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSearchCriteria)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPIProp>();
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveChanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProps)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteProps)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNamesFromIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsFromNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAddrBook>();
            let _ = (interface.vtable().OpenEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareEntryIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateOneOff)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NewEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Details)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RecipOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryDefaultRecipOpt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPAB)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPAB)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultDir)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultDir)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSearchPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSearchPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PrepareRecips)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDistList>();
            let _ = (interface.vtable().CreateEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyEntries)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteEntries)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPIAdviseSink>();
            let _ = (interface.vtable().OnNotify)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPIControl>();
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPIFolder>();
            let _ = (interface.vtable().CreateMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyMessages)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMessages)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetReadFlags)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMessageStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMessageStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveContentsSort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EmptyFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPIProgress>();
            let _ = (interface.vtable().Progress)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLimits)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPIStatus>();
            let _ = (interface.vtable().ValidateState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SettingsDialog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangePassword)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FlushQueues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMAPITable>();
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRowCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SeekRow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SeekRowApprox)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindRow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Restrict)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBookmark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeBookmark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SortTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QuerySortOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryRows)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().ExpandRow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CollapseRow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForCompletion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCollapseState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCollapseState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMessage>();
            let _ = (interface.vtable().GetAttachmentTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecipientTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ModifyRecipients)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SubmitMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReadFlag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMsgStore>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompareEntryIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetReceiveFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReceiveFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReceiveFolderTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StoreLogoff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortSubmit)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutgoingQueue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLockState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FinishedMsg)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyNewMail)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropData>();
            let _ = (interface.vtable().HrSetObjAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HrSetPropAccess)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HrGetPropAccess)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HrAddObjProps)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProviderAdmin>();
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProviderTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenProfileSection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITableData>();
            let _ = (interface.vtable().HrGetView)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HrModifyRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HrDeleteRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HrQueryRow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HrEnumRow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HrNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HrInsertRow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HrModifyRows)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HrDeleteRows)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWABExtInit>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWABObject>();
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocateBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocateMore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Backup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Import)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Find)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().VCardDisplay)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LDAPUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VCardCreate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VCardRetrieve)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMe)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMe)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportCacheable>();
            let _ = (interface.vtable().Dirty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Discard)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportClient>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MacAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IpAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PercentCompletion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JoinDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CpuUtilization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MemoryUtilization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkUtilization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserIdentity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportConfigurationManager>();
            let _ = (interface.vtable().ServicePolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiagnosticsPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_WdsTransportServicesRunning)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableWdsTransportServices)(interface.as_raw());
            let _ = (interface.vtable().DisableWdsTransportServices)(interface.as_raw());
            let _ = (interface.vtable().StartWdsTransportServices)(interface.as_raw());
            let _ = (interface.vtable().StopWdsTransportServices)(interface.as_raw());
            let _ = (interface.vtable().RestartWdsTransportServices)(interface.as_raw());
            let _ = (interface.vtable().NotifyWdsTransportServices)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportConfigurationManager2>();
            let _ = (interface.vtable().MulticastSessionPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportContent>();
            let _ = (interface.vtable().Namespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetrieveSessions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWdsTransportContentProvider>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializationRoutine)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportDiagnosticsPolicy>();
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Components)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetComponents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportManager>();
            let _ = (interface.vtable().GetWdsTransportServer)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportMulticastSessionPolicy>();
            let _ = (interface.vtable().SlowClientHandling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSlowClientHandling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoDisconnectThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoDisconnectThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MultistreamStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMultistreamStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SlowClientFallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSlowClientFallback)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportNamespace>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContentProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContentProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Configuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Registered)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Tombstoned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TombstoneTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Register)(interface.as_raw());
            let _ = (interface.vtable().Deregister)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().RetrieveContents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportNamespaceManager>();
            let _ = (interface.vtable().CreateNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RetrieveNamespace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RetrieveNamespaces)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportNamespaceScheduledCast>();
            let _ = (interface.vtable().StartTransmission)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWdsTransportNamespaceScheduledCastAutoStart>();
            let _ = (interface.vtable().MinimumClients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinimumClients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportServer>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetupManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConfigurationManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NamespaceManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectClient)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportServer2>();
            let _ = (interface.vtable().TftpManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportServicePolicy>();
            let _ = (interface.vtable().get_IpAddressSource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_IpAddressSource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_StartIpAddress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_StartIpAddress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_EndIpAddress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_EndIpAddress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEndPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkProfile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportServicePolicy2>();
            let _ = (interface.vtable().UdpPortPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUdpPortPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TftpMaximumBlockSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTftpMaximumBlockSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableTftpVariableWindowExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableTftpVariableWindowExtension)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportSession>();
            let _ = (interface.vtable().Content)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkInterfaceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkInterfaceAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransferRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MasterClientId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetrieveClients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWdsTransportSetupManager>();
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstalledFeatures)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Protocols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterContentProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeregisterContentProvider)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportSetupManager2>();
            let _ = (interface.vtable().TftpCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContentProviders)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportTftpClient>();
            let _ = (interface.vtable().FileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IpAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Timeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentFileOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlockSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWdsTransportTftpManager>();
            let _ = (interface.vtable().RetrieveTftpClients)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindCallbackRedirect>();
            let _ = (interface.vtable().Redirect)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindHttpSecurity>();
            let _ = (interface.vtable().GetIgnoreCertMask)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindProtocol>();
            let _ = (interface.vtable().CreateBinding)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICatalogFileInfo>();
            let _ = (interface.vtable().GetCatalogFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJavaTrust)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICodeInstall>();
            let _ = (interface.vtable().OnCodeInstallProblem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowForBindingUI>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataFilter>();
            let _ = (interface.vtable().DoEncode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DoDecode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEncodingLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEncodingFilterFactory>();
            let _ = (interface.vtable().FindBestFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetBindHandle>();
            let _ = (interface.vtable().GetBindHandle)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHttpNegotiate>();
            let _ = (interface.vtable().BeginningTransaction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnResponse)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHttpNegotiate2>();
            let _ = (interface.vtable().GetRootSecurityId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHttpNegotiate3>();
            let _ = (interface.vtable().GetSerializedClientCertContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHttpSecurity>();
            let _ = (interface.vtable().OnSecurityProblem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetBindInfo>();
            let _ = (interface.vtable().GetBindInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBindString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetBindInfoEx>();
            let _ = (interface.vtable().GetBindInfoEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetHostSecurityManager>();
            let _ = (interface.vtable().GetSecurityId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessUrlAction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryCustomPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetPriority>();
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetProtocol>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnlockRequest)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInternetProtocolRoot>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Continue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Suspend)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInternetProtocolEx>();
            let _ = (interface.vtable().StartEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetProtocolInfo>();
            let _ = (interface.vtable().ParseUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CombineUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetProtocolSink>();
            let _ = (interface.vtable().Switch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportProgress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReportData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReportResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetProtocolSinkStackable>();
            let _ = (interface.vtable().SwitchSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitSwitch)(interface.as_raw());
            let _ = (interface.vtable().RollbackSwitch)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInternetSecurityManager>();
            let _ = (interface.vtable().SetSecuritySite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecuritySite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MapUrlToZone)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSecurityId)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessUrlAction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryCustomPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZoneMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetZoneMappings)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetSecurityManagerEx>();
            let _ = (interface.vtable().ProcessUrlActionEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetSecurityManagerEx2>();
            let _ = (interface.vtable().MapUrlToZoneEx2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessUrlActionEx2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSecurityIdEx2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryCustomPolicyEx2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetSecurityMgrSite>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableModeless)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetSession>();
            let _ = (interface.vtable().RegisterNameSpace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterNameSpace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterMimeFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterMimeFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBinding)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSessionOption)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSessionOption)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetThreadSwitch>();
            let _ = (interface.vtable().Prepare)(interface.as_raw());
            let _ = (interface.vtable().Continue)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInternetZoneManager>();
            let _ = (interface.vtable().GetZoneAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZoneAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetZoneCustomPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZoneCustomPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetZoneActionPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZoneActionPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PromptAction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LogAction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateZoneEnumerator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetZoneAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyZoneEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTemplatePoliciesToZone)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetZoneManagerEx>();
            let _ = (interface.vtable().GetZoneActionPolicyEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZoneActionPolicyEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetZoneManagerEx2>();
            let _ = (interface.vtable().GetZoneAttributesEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetZoneSecurityState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIESecurityState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FixUnsecureSettings)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMonikerProp>();
            let _ = (interface.vtable().PutProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistMoniker>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveCompleted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurMoniker)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISoftDistExt>();
            let _ = (interface.vtable().ProcessSoftDist)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFirstCodeBase)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextCodeBase)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AsyncInstallDistributionUnit)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUriBuilderFactory>();
            let _ = (interface.vtable().CreateIUriBuilder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateInitializedIUriBuilder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUriContainer>();
            let _ = (interface.vtable().GetIUri)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinInetCacheHints>();
            let _ = (interface.vtable().SetCacheExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinInetCacheHints2>();
            let _ = (interface.vtable().SetCacheExtension2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinInetFileStream>();
            let _ = (interface.vtable().SetHandleForUnlock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDeleteFile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinInetHttpInfo>();
            let _ = (interface.vtable().QueryInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinInetInfo>();
            let _ = (interface.vtable().QueryOption)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinInetHttpTimeouts>();
            let _ = (interface.vtable().GetRequestTimeouts)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWrappedProtocol>();
            let _ = (interface.vtable().GetWrapperCode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IZoneIdentifier>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IZoneIdentifier2>();
            let _ = (interface.vtable().GetLastWriterPackageFamilyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLastWriterPackageFamilyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveLastWriterPackageFamilyName)(interface.as_raw());
            let _ = (interface.vtable().GetAppZoneId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppZoneId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAppZoneId)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEnumNetCfgBindingInterface>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumNetCfgBindingPath>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumNetCfgComponent>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfg>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw());
            let _ = (interface.vtable().Apply)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().EnumComponents)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindComponent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryNetCfgClass)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgBindingInterface>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpperComponent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLowerComponent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgBindingPath>();
            let _ = (interface.vtable().IsSamePathAs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSubPathOf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEnabled)(interface.as_raw());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPathToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumBindingInterfaces)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgClass>();
            let _ = (interface.vtable().FindComponent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumComponents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgClassSetup>();
            let _ = (interface.vtable().SelectAndInstall)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Install)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeInstall)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgClassSetup2>();
            let _ = (interface.vtable().UpdateNonEnumeratedComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgComponent>();
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHelpText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCharacteristics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInstanceGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPnpDevNodeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClassGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBindName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenParamKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RaisePropertyUi)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgComponentBindings>();
            let _ = (interface.vtable().BindTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnbindFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportsBindingInterface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsBoundTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsBindableTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumBindingPaths)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveBefore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveAfter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgComponentControl>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplyRegistryChanges)(interface.as_raw());
            let _ = (interface.vtable().ApplyPnpChanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelChanges)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetCfgComponentNotifyBinding>();
            let _ = (interface.vtable().QueryBindingPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyBindingPath)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgComponentNotifyGlobal>();
            let _ = (interface.vtable().GetSupportedNotifications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SysQueryBindingPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SysNotifyBindingPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SysNotifyComponent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgComponentPropertyUi>();
            let _ = (interface.vtable().QueryPropertyUi)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MergePropPages)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ValidateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyProperties)(interface.as_raw());
            let _ = (interface.vtable().CancelProperties)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetCfgComponentSetup>();
            let _ = (interface.vtable().Install)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Upgrade)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadAnswerFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Removing)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetCfgComponentSysPrep>();
            let _ = (interface.vtable().SaveAdapterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RestoreAdapterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgComponentUpperEdge>();
            let _ = (interface.vtable().GetInterfaceIdsForAdapter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddInterfacesToAdapter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveInterfacesFromAdapter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgLock>();
            let _ = (interface.vtable().AcquireWriteLock)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseWriteLock)(interface.as_raw());
            let _ = (interface.vtable().IsWriteLocked)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgPnpReconfigCallback>();
            let _ = (interface.vtable().SendPnpReconfig)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetCfgSysPrep>();
            let _ = (interface.vtable().HrSetupSetFirstDword)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HrSetupSetFirstString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HrSetupSetFirstStringAsBool)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HrSetupSetFirstMultiSzField)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetLanConnectionUiInfo>();
            let _ = (interface.vtable().GetDeviceGuid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetRasConnectionIpUiInfo>();
            let _ = (interface.vtable().GetUiInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvisioningDomain>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvisioningProfileWireless>();
            let _ = (interface.vtable().CreateProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IItemEnumerator>();
            let _ = (interface.vtable().Current)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISettingsContext>();
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Deserialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUserData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNamespaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStoredSettings)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RevertSetting)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISettingsEngine>();
            let _ = (interface.vtable().GetNamespaces)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetErrorDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSettingsIdentity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStoreStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnloadStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterNamespace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTargetInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSettingsContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSettingsContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplySettingsContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSettingsContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISettingsIdentity>();
            let _ = (interface.vtable().GetAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISettingsItem>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSettingType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValueRaw)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValueRaw)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HasChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Children)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSettingByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSettingByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSettingByPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListKeyInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateListElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveListElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestrictionFacets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestriction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISettingsNamespace>();
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSettingByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSettingByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSettingByPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttribute)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISettingsResult>();
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContextDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetInfo>();
            let _ = (interface.vtable().GetTargetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTemporaryStoreLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTemporaryStoreLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetProcessorArchitecture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetProcessorArchitecture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExpandTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExpandTargetPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetModulePath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWow64Context)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TranslateWow64)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSchemaHiveLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSchemaHiveLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSchemaHiveMountName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSchemaHiveMountName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIAssociatedIdentityProvider>();
            let _ = (interface.vtable().Begin_AssociateIdentity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_AssociateIdentity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_DisassociateIdentity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_DisassociateIdentity)(interface.as_raw());
            let _ = (interface.vtable().Begin_ChangeCredential)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_ChangeCredential)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIConnectedIdentityProvider>();
            let _ = (interface.vtable().Begin_ConnectIdentity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_ConnectIdentity)(interface.as_raw());
            let _ = (interface.vtable().Begin_DisconnectIdentity)(interface.as_raw());
            let _ = (interface.vtable().Finish_DisconnectIdentity)(interface.as_raw());
            let _ = (interface.vtable().Begin_IsConnected)(interface.as_raw());
            let _ = (interface.vtable().Finish_IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_GetUrl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_GetUrl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Begin_GetAccountState)(interface.as_raw());
            let _ = (interface.vtable().Finish_GetAccountState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIIdentityAdvise>();
            let _ = (interface.vtable().Begin_IdentityUpdated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_IdentityUpdated)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIIdentityAuthentication>();
            let _ = (interface.vtable().Begin_SetIdentityCredential)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_SetIdentityCredential)(interface.as_raw());
            let _ = (interface.vtable().Begin_ValidateIdentityCredential)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_ValidateIdentityCredential)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIIdentityProvider>();
            let _ = (interface.vtable().Begin_GetIdentityEnum)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_GetIdentityEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_Create)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_Create)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_Import)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_Import)(interface.as_raw());
            let _ = (interface.vtable().Begin_Delete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_Delete)(interface.as_raw());
            let _ = (interface.vtable().Begin_FindByUniqueID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_FindByUniqueID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_GetProviderPropertyStore)(interface.as_raw());
            let _ = (interface.vtable().Finish_GetProviderPropertyStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_Advise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_UnAdvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_UnAdvise)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIIdentityStore>();
            let _ = (interface.vtable().Begin_GetCount)(interface.as_raw());
            let _ = (interface.vtable().Finish_GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Begin_AddToCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_AddToCache)(interface.as_raw());
            let _ = (interface.vtable().Begin_ConvertToSid)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_ConvertToSid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Begin_EnumerateIdentities)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_EnumerateIdentities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_Reset)(interface.as_raw());
            let _ = (interface.vtable().Finish_Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIIdentityStoreEx>();
            let _ = (interface.vtable().Begin_CreateConnectedIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_CreateConnectedIdentity)(interface.as_raw());
            let _ = (interface.vtable().Begin_DeleteConnectedIdentity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_DeleteConnectedIdentity)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAssociatedIdentityProvider>();
            let _ = (interface.vtable().AssociateIdentity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisassociateIdentity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeCredential)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConnectedIdentityProvider>();
            let _ = (interface.vtable().ConnectIdentity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectIdentity)(interface.as_raw());
            let _ = (interface.vtable().IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAccountState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIdentityAdvise>();
            let _ = (interface.vtable().IdentityUpdated)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIdentityAuthentication>();
            let _ = (interface.vtable().SetIdentityCredential)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ValidateIdentityCredential)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIdentityProvider>();
            let _ = (interface.vtable().GetIdentityEnum)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Import)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindByUniqueID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProviderPropertyStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnAdvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIdentityStore>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddToCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertToSid)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateIdentities)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IIdentityStoreEx>();
            let _ = (interface.vtable().CreateConnectedIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteConnectedIdentity)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectWriterLock>();
            let _ = (interface.vtable().WaitForWriteAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseWriteAccess)(interface.as_raw());
            let _ = (interface.vtable().HaveWriteAccess)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEnumSTATPROPSETSTG>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSTATPROPSTG>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSTATSTG>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFillLockBytes>();
            let _ = (interface.vtable().FillAppend)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillAt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFillSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILayoutStorage>();
            let _ = (interface.vtable().LayoutScript)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginMonitor)(interface.as_raw());
            let _ = (interface.vtable().EndMonitor)(interface.as_raw());
            let _ = (interface.vtable().ReLayoutDocfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReLayoutDocfileOnILockBytes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILockBytes>();
            let _ = (interface.vtable().ReadAt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteAt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stat)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistStorage>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().InitNew)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HandsOffStorage)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyBag>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyBag2>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CountProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertySetStorage>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyStorage>();
            let _ = (interface.vtable().ReadMultiple)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteMultiple)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMultiple)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPropertyNames)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePropertyNames)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePropertyNames)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().Enum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRootStorage>();
            let _ = (interface.vtable().SwitchToFile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStorage>();
            let _ = (interface.vtable().CreateStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveElementTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().EnumElements)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenameElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetElementTimes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStateBits)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Stat)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSMan>();
            let _ = (interface.vtable().CreateSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommandLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManConnectionOptions>();
            let _ = (interface.vtable().UserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManConnectionOptionsEx>();
            let _ = (interface.vtable().CertificateThumbprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCertificateThumbprint)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManConnectionOptionsEx2>();
            let _ = (interface.vtable().SetProxy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProxyIEConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProxyWinHttpConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProxyAutoDetect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProxyNoProxyServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProxyAuthenticationUseNegotiate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProxyAuthenticationUseBasic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProxyAuthenticationUseDigest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManEnumerator>();
            let _ = (interface.vtable().ReadItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AtEndOfStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManEx>();
            let _ = (interface.vtable().CreateResourceLocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionFlagUTF8)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagCredUsernamePassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagSkipCACheck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagSkipCNCheck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagUseDigest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagUseNegotiate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagUseBasic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagUseKerberos)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagNoEncryption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagEnableSPNServerPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagUseNoAuthentication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagNonXmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagReturnEPR)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagReturnObjectAndEPR)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerationFlagHierarchyDeep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagHierarchyShallow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagHierarchyDeepBasePropsOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagReturnObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManEx2>();
            let _ = (interface.vtable().SessionFlagUseClientCertificate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManEx3>();
            let _ = (interface.vtable().SessionFlagUTF16)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagUseCredSsp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagAssociationInstance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationFlagAssociatedInstance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagSkipRevocationCheck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagAllowNegotiateImplicitCredentials)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionFlagUseSsl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManInternal>();
            let _ = (interface.vtable().ConfigSDDL)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManResourceLocator>();
            let _ = (interface.vtable().SetResourceURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResourceURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSelector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearSelectors)(interface.as_raw());
            let _ = (interface.vtable().FragmentPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFragmentPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FragmentDialect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFragmentDialect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddOption)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMustUnderstandOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MustUnderstandOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearOptions)(interface.as_raw());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSManSession>();
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Put)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Enumerate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Identify)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BatchItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBatchItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Timeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimeout)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIFtpAuthenticationProvider>();
            let _ = (interface.vtable().Begin_AuthenticateUser)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_AuthenticateUser)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIFtpAuthorizationProvider>();
            let _ = (interface.vtable().Begin_GetUserAccessPermission)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_GetUserAccessPermission)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIFtpHomeDirectoryProvider>();
            let _ = (interface.vtable().Begin_GetUserHomeDirectoryData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_GetUserHomeDirectoryData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIFtpLogProvider>();
            let _ = (interface.vtable().Begin_Log)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_Log)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIFtpPostprocessProvider>();
            let _ = (interface.vtable().Begin_HandlePostprocess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_HandlePostprocess)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIFtpPreprocessProvider>();
            let _ = (interface.vtable().Begin_HandlePreprocess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_HandlePreprocess)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIFtpRoleProvider>();
            let _ = (interface.vtable().Begin_IsUserInRole)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_IsUserInRole)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIMSAdminBaseSinkW>();
            let _ = (interface.vtable().Begin_SinkNotify)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_SinkNotify)(interface.as_raw());
            let _ = (interface.vtable().Begin_ShutdownNotify)(interface.as_raw());
            let _ = (interface.vtable().Finish_ShutdownNotify)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IADMEXT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().EnumDcomCLSIDs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFtpAuthenticationProvider>();
            let _ = (interface.vtable().AuthenticateUser)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFtpAuthorizationProvider>();
            let _ = (interface.vtable().GetUserAccessPermission)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFtpHomeDirectoryProvider>();
            let _ = (interface.vtable().GetUserHomeDirectoryData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFtpLogProvider>();
            let _ = (interface.vtable().Log)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFtpPostprocessProvider>();
            let _ = (interface.vtable().HandlePostprocess)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFtpPreprocessProvider>();
            let _ = (interface.vtable().HandlePreprocess)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFtpProviderConstruct>();
            let _ = (interface.vtable().Construct)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFtpRoleProvider>();
            let _ = (interface.vtable().IsUserInRole)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSAdminBase2W>();
            let _ = (interface.vtable().BackupWithPasswd)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RestoreWithPasswd)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Export)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Import)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RestoreHistory)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumHistory)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSAdminBaseW>();
            let _ = (interface.vtable().AddKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteChildKeys)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumKeys)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenameKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteAllData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDataPaths)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangePermissions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveData)(interface.as_raw());
            let _ = (interface.vtable().GetHandleInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemChangeNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataSetNumber)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLastChangeTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastChangeTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeyExchangePhase1)(interface.as_raw());
            let _ = (interface.vtable().KeyExchangePhase2)(interface.as_raw());
            let _ = (interface.vtable().Backup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Restore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumBackups)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteBackup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnmarshalInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServerGuid)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSAdminBase3W>();
            let _ = (interface.vtable().GetChildPaths)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSAdminBaseSinkW>();
            let _ = (interface.vtable().SinkNotify)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShutdownNotify)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSImpExpHelpW>();
            let _ = (interface.vtable().EnumeratePathsInFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFindSimilarResults>();
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextFileId)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcComparator>();
            let _ = (interface.vtable().Process)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcFileReader>();
            let _ = (interface.vtable().GetFileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilePosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcFileWriter>();
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Truncate)(interface.as_raw());
            let _ = (interface.vtable().DeleteOnClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRdcGenerator>();
            let _ = (interface.vtable().GetGeneratorParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Process)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcGeneratorFilterMaxParameters>();
            let _ = (interface.vtable().GetHorizonSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHorizonSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHashWindowSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashWindowSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcGeneratorParameters>();
            let _ = (interface.vtable().GetGeneratorParametersType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParametersVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSerializeSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcLibrary>();
            let _ = (interface.vtable().ComputeDefaultRecursionDepth)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateGeneratorParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenGeneratorParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateGenerator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateComparator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSignatureReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRDCVersion)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcSignatureReader>();
            let _ = (interface.vtable().ReadHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadSignatures)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRdcSimilarityGenerator>();
            let _ = (interface.vtable().EnableSimilarity)(interface.as_raw());
            let _ = (interface.vtable().Results)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimilarity>();
            let _ = (interface.vtable().CreateTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTableIndirect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSimilarFileId)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyAndSwap)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimilarityFileIdTable>();
            let _ = (interface.vtable().CreateTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTableIndirect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Lookup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Invalidate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimilarityReportProgress>();
            let _ = (interface.vtable().ReportProgress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimilarityTableDumpState>();
            let _ = (interface.vtable().GetNextData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimilarityTraitsMappedView>();
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().Unmap)(interface.as_raw());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetView)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimilarityTraitsMapping>();
            let _ = (interface.vtable().CloseMapping)(interface.as_raw());
            let _ = (interface.vtable().SetFileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResizeMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateView)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimilarityTraitsTable>();
            let _ = (interface.vtable().CreateTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTableIndirect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSimilarFileIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginDump)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertSrvSetup>();
            let _ = (interface.vtable().CAErrorId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAErrorString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDefaults)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCASetupProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCASetupProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPropertyEditable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedCATypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProviderNameList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyLengthList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHashAlgorithmList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPrivateKeyContainerList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExistingCACertificates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAImportPFX)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCADistinguishedName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDatabaseInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParentCAInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWebCAInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Install)(interface.as_raw());
            let _ = (interface.vtable().PreUnInstall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostUnInstall)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICertSrvSetupKeyInformation>();
            let _ = (interface.vtable().ProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Existing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExisting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContainerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContainerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExistingCACertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExistingCACertificate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertSrvSetupKeyInformationCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertificateEnrollmentPolicyServerSetup>();
            let _ = (interface.vtable().ErrorString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeInstallDefaults)(interface.as_raw());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Install)(interface.as_raw());
            let _ = (interface.vtable().UnInstall)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertificateEnrollmentServerSetup>();
            let _ = (interface.vtable().ErrorString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeInstallDefaults)(interface.as_raw());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetApplicationPoolCredentials)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Install)(interface.as_raw());
            let _ = (interface.vtable().UnInstall)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSCEPSetup>();
            let _ = (interface.vtable().MSCEPErrorId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MSCEPErrorString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDefaults)(interface.as_raw());
            let _ = (interface.vtable().GetMSCEPSetupProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMSCEPSetupProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAccountInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsMSCEPStoreEmpty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProviderNameList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyLengthList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Install)(interface.as_raw());
            let _ = (interface.vtable().PreUnInstall)(interface.as_raw());
            let _ = (interface.vtable().PostUnInstall)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMLOperatorAttributes>();
            let _ = (interface.vtable().GetAttributeElementCount)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringAttributeElementLength)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringAttributeElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorKernel>();
            let _ = (interface.vtable().Compute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorKernelContext>();
            let _ = (interface.vtable().GetInputTensor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputTensor)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputTensor2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocateTemporaryData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExecutionInterface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorKernelCreationContext>();
            let _ = (interface.vtable().GetInputCount)(interface.as_raw());
            let _ = (interface.vtable().GetOutputCount)(interface.as_raw());
            let _ = (interface.vtable().IsInputValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOutputValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputEdgeDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputEdgeDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasTensorShapeDescription)(interface.as_raw());
            let _ = (interface.vtable().GetTensorShapeDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionInterface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorKernelFactory>();
            let _ = (interface.vtable().CreateKernel)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorRegistry>();
            let _ = (interface.vtable().RegisterOperatorSetSchema)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterOperatorKernel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorShapeInferenceContext>();
            let _ = (interface.vtable().GetInputCount)(interface.as_raw());
            let _ = (interface.vtable().GetOutputCount)(interface.as_raw());
            let _ = (interface.vtable().IsInputValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOutputValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputEdgeDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputTensorDimensionCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputTensorShape)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputTensorShape)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorShapeInferrer>();
            let _ = (interface.vtable().InferOutputShapes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorTensor>();
            let _ = (interface.vtable().GetDimensionCount)(interface.as_raw());
            let _ = (interface.vtable().GetShape)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTensorDataType)(interface.as_raw());
            let _ = (interface.vtable().IsCpuData)(interface.as_raw());
            let _ = (interface.vtable().IsDataInterface)(interface.as_raw());
            let _ = (interface.vtable().GetData)(interface.as_raw());
            let _ = (interface.vtable().GetDataInterface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorTensorShapeDescription>();
            let _ = (interface.vtable().GetInputTensorDimensionCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputTensorShape)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HasOutputShapeDescription)(interface.as_raw());
            let _ = (interface.vtable().GetOutputTensorDimensionCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputTensorShape)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorTypeInferenceContext>();
            let _ = (interface.vtable().GetInputCount)(interface.as_raw());
            let _ = (interface.vtable().GetOutputCount)(interface.as_raw());
            let _ = (interface.vtable().IsInputValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOutputValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputEdgeDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputEdgeDescription)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMLOperatorTypeInferrer>();
            let _ = (interface.vtable().InferOutputTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinMLEvaluationContext>();
            let _ = (interface.vtable().BindValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValueByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWinMLModel>();
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateMetadata)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateModelInputs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateModelOutputs)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinMLRuntime>();
            let _ = (interface.vtable().LoadModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEvaluationContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateModel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinMLRuntimeFactory>();
            let _ = (interface.vtable().CreateRuntime)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IITDatabase>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().CreateObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectPersistence)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IITPropList>();
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Set2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Set3)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().SetPersist)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPersist2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFirst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHeaderSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveDataToStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadFromMem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveToMem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistStreamInit>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSizeMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitNew)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IITResultSet>();
            let _ = (interface.vtable().SetColumnPriority)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetColumnHeap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKeyProp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Add2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Add3)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Add4)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Set2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Set3)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Set4)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyProp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnPriority)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRowCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumn)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColumn2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColumnFromPropID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().ClearRows)(interface.as_raw());
            let _ = (interface.vtable().Free)(interface.as_raw());
            let _ = (interface.vtable().IsCompleted)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRowStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColumnStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStemSink>();
            let _ = (interface.vtable().PutAltWord)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PutWord)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStemmerConfig>();
            let _ = (interface.vtable().SetLocaleInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocaleInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetControlInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControlInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadExternalStemmerData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWordBreakerConfig>();
            let _ = (interface.vtable().SetLocaleInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocaleInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBreakWordType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakWordType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetControlInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControlInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadExternalBreakerData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWordStemmer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWordStemmer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumNetworkConnections>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumNetworks>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetwork>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDomainType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkConnections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeCreatedAndConnected)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsConnectedToInternet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCategory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetwork2>();
            let _ = (interface.vtable().IsDomainAuthenticatedBy)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkConnection>();
            let _ = (interface.vtable().GetNetwork)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsConnectedToInternet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAdapterId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDomainType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkConnection2>();
            let _ = (interface.vtable().IsDomainAuthenticatedBy)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkConnectionCost>();
            let _ = (interface.vtable().GetCost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataPlanStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkConnectionCostEvents>();
            let _ = (interface.vtable().ConnectionCostChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectionDataPlanStatusChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkConnectionEvents>();
            let _ = (interface.vtable().NetworkConnectionConnectivityChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NetworkConnectionPropertyChanged)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkCostManager>();
            let _ = (interface.vtable().GetCost)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDataPlanStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDestinationAddresses)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkCostManagerEvents>();
            let _ = (interface.vtable().CostChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DataPlanStatusChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkEvents>();
            let _ = (interface.vtable().NetworkAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkConnectivityChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NetworkPropertyChanged)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkListManager>();
            let _ = (interface.vtable().GetNetworks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNetwork)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNetworkConnections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkConnection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsConnectedToInternet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSimulatedProfileInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearSimulatedProfileInfo)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetworkListManagerEvents>();
            let _ = (interface.vtable().ConnectivityChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDot11AdHocInterface>();
            let _ = (interface.vtable().GetDeviceSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDot11d)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAdHocCapable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRadioOn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActiveNetwork)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIEnumSecuritySettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIEnumDot11AdHocNetworks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDot11AdHocInterfaceNotificationSink>();
            let _ = (interface.vtable().OnConnectionStatusChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDot11AdHocManager>();
            let _ = (interface.vtable().CreateNetwork)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CommitCreatedNetwork)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIEnumDot11AdHocNetworks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIEnumDot11AdHocInterfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetwork)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDot11AdHocManagerNotificationSink>();
            let _ = (interface.vtable().OnNetworkAdd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnNetworkRemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnInterfaceAdd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnInterfaceRemove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDot11AdHocNetwork>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProfileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteProfile)(interface.as_raw());
            let _ = (interface.vtable().GetSignalQuality)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSecuritySetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContextGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDot11AdHocNetworkNotificationSink>();
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnConnectFail)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDot11AdHocSecuritySettings>();
            let _ = (interface.vtable().GetDot11AuthAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDot11CipherAlgorithm)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDot11AdHocInterfaces>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDot11AdHocNetworks>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDot11AdHocSecuritySettings>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISdo>();
            let _ = (interface.vtable().GetPropertyInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PutProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Apply)(interface.as_raw());
            let _ = (interface.vtable().Restore)(interface.as_raw());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISdoCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAll)(interface.as_raw());
            let _ = (interface.vtable().Reload)(interface.as_raw());
            let _ = (interface.vtable().IsNameUnique)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISdoDictionaryOld>();
            let _ = (interface.vtable().EnumAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumAttributeValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeID)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISdoMachine>();
            let _ = (interface.vtable().Attach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDictionarySDO)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceSDO)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUserSDO)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOSType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDomainType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDirectoryAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttachedComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSDOSchema)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISdoMachine2>();
            let _ = (interface.vtable().GetTemplatesSDO)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableTemplates)(interface.as_raw());
            let _ = (interface.vtable().SyncConfigAgainstTemplates)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ImportRemoteTemplates)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reload)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISdoServiceControl>();
            let _ = (interface.vtable().StartService)(interface.as_raw());
            let _ = (interface.vtable().StopService)(interface.as_raw());
            let _ = (interface.vtable().GetServiceStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetService)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITemplateSdo>();
            let _ = (interface.vtable().AddToCollection)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddToSdo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddToSdoAsProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICallFrame>();
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIIDAndMethod)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNames)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackLocation)(interface.as_raw());
            let _ = (interface.vtable().SetStackLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReturnValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReturnValue)(interface.as_raw());
            let _ = (interface.vtable().GetParamInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParam)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParam)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Free)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FreeParam)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WalkFrame)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMarshalSizeMax)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Marshal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unmarshal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseMarshalData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICallFrameEvents>();
            let _ = (interface.vtable().OnCall)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICallFrameWalker>();
            let _ = (interface.vtable().OnWalkInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICallIndirect>();
            let _ = (interface.vtable().CallIndirect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMethodInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIID)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICallInterceptor>();
            let _ = (interface.vtable().RegisterSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRegisteredSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICallUnmarshal>();
            let _ = (interface.vtable().Unmarshal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseMarshalData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInterfaceRelated>();
            let _ = (interface.vtable().SetIID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICameraUIControl>();
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Suspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentViewType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActiveItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectedItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveCapturedItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICameraUIControlEventCallback>();
            let _ = (interface.vtable().OnStartupComplete)(interface.as_raw());
            let _ = (interface.vtable().OnSuspendComplete)(interface.as_raw());
            let _ = (interface.vtable().OnItemCaptured)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnItemDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnClosed)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IClipServiceNotificationHelper>();
            let _ = (interface.vtable().ShowToast)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContainerActivationHelper>();
            let _ = (interface.vtable().CanActivateClientVM)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDefaultBrowserSyncSettings>();
            let _ = (interface.vtable().IsEnabled)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDeleteBrowsingHistory>();
            let _ = (interface.vtable().DeleteBrowsingHistory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEditionUpgradeBroker>();
            let _ = (interface.vtable().InitializeParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateOperatingSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowProductKeyUI)(interface.as_raw());
            let _ = (interface.vtable().CanUpgrade)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEditionUpgradeHelper>();
            let _ = (interface.vtable().CanUpgrade)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateOperatingSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowProductKeyUI)(interface.as_raw());
            let _ = (interface.vtable().GetOsProductContentId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGenuineLocalStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFClipNotificationHelper>();
            let _ = (interface.vtable().ShowSystemDialog)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsLockModeHelper>();
            let _ = (interface.vtable().GetSMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLBindingTable>();
            let _ = (interface.vtable().BindInputs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BindOutputs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BindTemporaryResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindPersistentResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLDeviceChild>();
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLObject>();
            let _ = (interface.vtable().GetPrivateData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPrivateData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPrivateDataInterface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLCommandRecorder>();
            let _ = (interface.vtable().RecordDispatch)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLDebugDevice>();
            let _ = (interface.vtable().SetMuteDebugOutput)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLDevice>();
            let _ = (interface.vtable().CheckFeatureSupport)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateOperator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompileOperator)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateOperatorInitializer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateCommandRecorder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBindingTable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Evict)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MakeResident)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceRemovedReason)(interface.as_raw());
            let _ = (interface.vtable().GetParentDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLDevice1>();
            let _ = (interface.vtable().CompileGraph)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMLDispatchable>();
            let mut out_1 = core::mem::MaybeUninit::<windows::Win32::AI::MachineLearning::DirectML::DML_BINDING_PROPERTIES>::uninit();
            let _ = (interface.vtable().GetBindingProperties)(interface.as_raw(), out_1.as_mut_ptr());
        }
        {
            let interface = object.as_interface::<IDMLPageable>();
        }
        {
            let interface = object.as_interface::<IDMLOperatorInitializer>();
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugExtendedProperty>();
            let _ = (interface.vtable().GetExtendedPropertyInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumExtendedMembers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugProperty>();
            let _ = (interface.vtable().GetPropertyInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtendedInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValueAsString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumMembers)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugPropertyEnumType_All>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDebugExtendedPropertyInfo>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDebugPropertyInfo>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectSafety>();
            let _ = (interface.vtable().GetInterfaceSafetyOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInterfaceSafetyOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPerPropertyBrowsing2>();
            let _ = (interface.vtable().GetDisplayString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MapPropertyToPage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPredefinedStrings)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPredefinedValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITraceEvent>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventRecord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPayload)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessorIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetThreadTimes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActivityId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimeStamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITraceEventCallback>();
            let _ = (interface.vtable().OnBeginProcessTrace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnFinalizeProcessTrace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITraceRelogger>();
            let _ = (interface.vtable().AddLogfileTraceStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddRealtimeTraceStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Inject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEventInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessTrace)(interface.as_raw());
            let _ = (interface.vtable().SetOutputFilename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompressionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetDiagExtensibleHelper>();
            let _ = (interface.vtable().ResolveAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetDiagHelper>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDiagnosticsInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LowHealth)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HighUtilization)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLowerHypotheses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDownStreamHypotheses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHigherHypotheses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUpStreamHypotheses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Repair)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Validate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRepairInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLifeTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLifeTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCacheTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Cleanup)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetDiagHelperEx>();
            let _ = (interface.vtable().ReconfirmLowHealth)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUtilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReproduceFailure)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetDiagHelperInfo>();
            let _ = (interface.vtable().GetAttributeInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INetDiagHelperUtilFactory>();
            let _ = (interface.vtable().CreateUtilityInstance)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinHttpRequest>();
            let _ = (interface.vtable().SetProxy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCredentials)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRequestHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResponseHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllResponseHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Send)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResponseText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResponseBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResponseStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Option)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Option)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForResponse)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().SetTimeouts)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClientCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoLogonPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinHttpRequestEvents>();
            let _ = (interface.vtable().OnResponseStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnResponseDataAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnResponseFinished)(interface.as_raw());
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccountingProviderConfig>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Configure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAuthenticationProviderConfig>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Configure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEAPProviderConfig>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ServerInvokeConfigUI)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RouterInvokeConfigUI)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RouterInvokeCredentialsUI)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEAPProviderConfig2>();
            let _ = (interface.vtable().ServerInvokeConfigUI2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGlobalConfig)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEAPProviderConfig3>();
            let _ = (interface.vtable().ServerInvokeCertificateConfigUI)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRouterProtocolConfig>();
            let _ = (interface.vtable().AddProtocol)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveProtocol)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensLogon>();
            let _ = (interface.vtable().Logon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Logoff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartShell)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayLock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayUnlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartScreenSaver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopScreenSaver)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensLogon2>();
            let _ = (interface.vtable().Logon)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Logoff)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionDisconnect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionReconnect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostShell)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensNetwork>();
            let _ = (interface.vtable().ConnectionMade)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectionMadeNoQOCInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectionLost)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DestinationReachable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestinationReachableNoQOCInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensOnNow>();
            let _ = (interface.vtable().OnACPower)(interface.as_raw());
            let _ = (interface.vtable().OnBatteryPower)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BatteryLow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSCDefaultProduct>();
            let _ = (interface.vtable().SetDefaultProduct)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSCProductList>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWscProduct>();
            let _ = (interface.vtable().ProductName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProductState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignatureStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemediationPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProductStateTimestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProductGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProductIsDefault)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWscProduct2>();
            let _ = (interface.vtable().AntivirusScanSubstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AntivirusSettingsSubstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AntivirusProtectionUpdateSubstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirewallDomainProfileSubstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirewallPrivateProfileSubstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirewallPublicProfileSubstatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWscProduct3>();
            let _ = (interface.vtable().AntivirusDaysUntilExpired)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWPCGamesSettings>();
            let _ = (interface.vtable().IsBlocked)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWPCSettings>();
            let _ = (interface.vtable().IsLoggingRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastSettingsChangeTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestrictions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWPCProviderConfig>();
            let _ = (interface.vtable().GetUserSummary)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Configure)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestOverride)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWPCProviderState>();
            let _ = (interface.vtable().Enable)(interface.as_raw());
            let _ = (interface.vtable().Disable)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWPCProviderSupport>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWPCWebSettings>();
            let _ = (interface.vtable().GetSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestURLOverride)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsParentalControls>();
            let _ = (interface.vtable().GetGamesSettings)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsParentalControlsCore>();
            let _ = (interface.vtable().GetVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserSettings)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWebSettings)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWebFilterInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDialBranding>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBitmap)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDialEngine>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Dial)(interface.as_raw());
            let _ = (interface.vtable().HangUp)(interface.as_raw());
            let _ = (interface.vtable().GetConnectedState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDialEventSink>();
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProofOfPossessionCookieInfoManager>();
            let _ = (interface.vtable().GetCookieInfoForUri)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProofOfPossessionCookieInfoManager2>();
            let _ = (interface.vtable().GetCookieInfoWithUriForAccount)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWCNConnectNotify>();
            let _ = (interface.vtable().ConnectSucceeded)(interface.as_raw());
            let _ = (interface.vtable().ConnectFailed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWCNDevice>();
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIntegerAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNetworkProfile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNetworkProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVendorExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVendorExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw());
            let _ = (interface.vtable().SetNFCPasswordParams)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAmsiStream>();
            let _ = (interface.vtable().GetAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAntimalware>();
            let _ = (interface.vtable().Scan)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAntimalware2>();
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAntimalwareProvider>();
            let _ = (interface.vtable().Scan)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAntimalwareProvider2>();
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAntimalwareUacProvider>();
            let _ = (interface.vtable().UacScan)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRtwqAsyncCallback>();
            let _ = (interface.vtable().GetParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRtwqAsyncResult>();
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStateNoAddRef)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRtwqPlatformEvents>();
            let _ = (interface.vtable().InitializationComplete)(interface.as_raw());
            let _ = (interface.vtable().ShutdownStart)(interface.as_raw());
            let _ = (interface.vtable().ShutdownComplete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IChannelCredentials>();
            let _ = (interface.vtable().SetWindowsCredential)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUserNameCredential)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClientCertificateFromStore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClientCertificateFromStoreByName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClientCertificateFromFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultServiceCertificateFromStore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultServiceCertificateFromStoreByName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultServiceCertificateFromFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetServiceCertificateAuthentication)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIssuedToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1746,
        "every cataloged Windows.Win32.Globalization,Windows.Win32.System.AddressBook,Windows.Win32.System.DeploymentServices,Windows.Win32.System.Com.Urlmon,Windows.Win32.NetworkManagement.NetManagement,Windows.Win32.System.SettingsManagementInfrastructure,Windows.Win32.Security.Authentication.Identity.Provider,Windows.Win32.System.Com.StructuredStorage,Windows.Win32.System.RemoteManagement,Windows.Win32.System.Iis,Windows.Win32.Networking.RemoteDifferentialCompression,Windows.Win32.Security.Cryptography,Windows.Win32.AI.MachineLearning.WinML,Windows.Win32.Data.HtmlHelp,Windows.Win32.Networking.NetworkListManager,Windows.Win32.NetworkManagement.WiFi,Windows.Win32.NetworkManagement.NetworkPolicyServer,Windows.Win32.System.Com.CallObj,Windows.Win32.System.WindowsProgramming,Windows.Win32.AI.MachineLearning.DirectML,Windows.Win32.System.Diagnostics.Debug,Windows.Win32.System.Diagnostics.Etw,Windows.Win32.NetworkManagement.NetworkDiagnosticsFramework,Windows.Win32.Networking.WinHttp,Windows.Win32.Security.ExtensibleAuthenticationProtocol,Windows.Win32.System.EventNotificationService,Windows.Win32.System.SecurityCenter,Windows.Win32.System.ParentalControls,Windows.Win32.Networking.WinInet,Windows.Win32.NetworkManagement.WindowsConnectNow,Windows.Win32.System.Antimalware,Windows.Win32.System.Threading,Windows.Win32.System.Com.ChannelCredentials COM method and required base vtable slot was dispatched"
    );
}
