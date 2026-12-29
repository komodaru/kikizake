#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Security::EnterpriseData::*;
use windows::Win32::System::WinRT::*;
use windows::Win32::System::WinRT::AllJoyn::*;
use windows::Win32::System::WinRT::Composition::*;
use windows::Win32::System::WinRT::CoreInputView::*;
use windows::Win32::System::WinRT::Display::*;
use windows::Win32::System::WinRT::Graphics::Capture::*;
use windows::Win32::System::WinRT::Graphics::Direct2D::*;
use windows::Win32::System::WinRT::Graphics::Imaging::*;
use windows::Win32::System::WinRT::Holographic::*;
use windows::Win32::System::WinRT::Isolation::*;
use windows::Win32::System::WinRT::ML::*;
use windows::Win32::System::WinRT::Media::*;
use windows::Win32::System::WinRT::Pdf::*;
use windows::Win32::System::WinRT::Printing::*;
use windows::Win32::System::WinRT::Shell::*;
use windows::Win32::System::WinRT::Storage::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAccountsSettingsPaneInterop,
    IActivationFactory,
    IAgileReference,
    IApartmentShutdown,
    IAppServiceConnectionExtendedExecution,
    IBufferByteAccess,
    ICastingController,
    ICastingEventHandler,
    ICastingSourceInfo,
    ICoreInputInterop,
    ICoreInputInterop2,
    ICoreWindowAdapterInterop,
    ICoreWindowComponentInterop,
    ICoreWindowInterop,
    ICorrelationVectorInformation,
    ICorrelationVectorSource,
    IDragDropManagerInterop,
    IHolographicSpaceInterop,
    IInputPaneInterop,
    ILanguageExceptionErrorInfo,
    ILanguageExceptionErrorInfo2,
    ILanguageExceptionStackBackTrace,
    ILanguageExceptionTransform,
    IMemoryBufferByteAccess,
    IMessageDispatcher,
    IPlayToManagerInterop,
    IRestrictedErrorInfo,
    IShareWindowCommandEventArgsInterop,
    IShareWindowCommandSourceInterop,
    ISpatialInteractionManagerInterop,
    ISystemMediaTransportControlsInterop,
    IUIViewSettingsInterop,
    IUserActivityInterop,
    IUserActivityRequestManagerInterop,
    IUserActivitySourceHostInterop,
    IUserConsentVerifierInterop,
    IWeakReference,
    IWeakReferenceSource,
    IWebAuthenticationCoreManagerInterop,
    ICompositionCapabilitiesInteropFactory,
    ICompositionDrawingSurfaceInterop,
    ICompositionDrawingSurfaceInterop2,
    ICompositionGraphicsDeviceInterop,
    ICompositionTextureInterop,
    ICompositorDesktopInterop,
    ICompositorInterop,
    ICompositorInterop2,
    IDesktopWindowTargetInterop,
    IVisualInteractionSourceInterop,
    IPrintDocumentPageSource,
    IPrintManagerInterop,
    IPrintPreviewPageCollection,
    IPrintWorkflowConfigurationNative,
    IPrintWorkflowObjectModelSourceFileContentNative,
    IPrintWorkflowXpsObjectModelTargetPackageNative,
    IPrintWorkflowXpsReceiver,
    IPrintWorkflowXpsReceiver2,
    IPrinting3DManagerInterop,
    IProtectionPolicyManagerInterop,
    IProtectionPolicyManagerInterop2,
    IProtectionPolicyManagerInterop3,
    IHolographicCameraInterop,
    IHolographicCameraRenderingParametersInterop,
    IHolographicQuadLayerInterop,
    IHolographicQuadLayerUpdateParametersInterop,
    IGeometrySource2DInterop,
    IGraphicsEffectD2D1Interop,
    ILearningModelDeviceFactoryNative,
    ILearningModelOperatorProviderNative,
    ILearningModelSessionOptionsNative,
    ILearningModelSessionOptionsNative1,
    ITensorNative,
    ITensorStaticsNative,
    IOplockBreakingHandler,
    IRandomAccessStreamFileAccessMode,
    IStorageFolderHandleAccess,
    IStorageItemHandleAccess,
    IUnbufferedFileHandleOplockCallback,
    IUnbufferedFileHandleProvider,
    IWindowsDevicesAllJoynBusAttachmentFactoryInterop,
    IWindowsDevicesAllJoynBusAttachmentInterop,
    IWindowsDevicesAllJoynBusObjectFactoryInterop,
    IWindowsDevicesAllJoynBusObjectInterop,
    IAudioFrameNative,
    IAudioFrameNativeFactory,
    IVideoFrameNative,
    IVideoFrameNativeFactory,
    IDisplayDeviceInterop,
    IDisplayPathInterop,
    IGraphicsCaptureItemInterop,
    IPdfRendererNative,
    ISoftwareBitmapNative,
    ISoftwareBitmapNativeFactory,
    ICoreFrameworkInputViewInterop,
    IIsolatedEnvironmentInterop,
    IDDEInitializer
)]
#[derive(Default)]
struct WinrtContractMock {
    invocations: AtomicUsize,
}

impl WinrtContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IAccountsSettingsPaneInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, accountssettingspane: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowManageAccountsForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, asyncaction: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowAddAccountForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, asyncaction: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IActivationFactory_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn ActivateInstance(&self) -> windows_core::Result<windows_core::IInspectable>;);
}

impl IAgileReference_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Resolve(&self, riid: *const windows_core::GUID, ppvobjectreference: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IApartmentShutdown_Impl for WinrtContractMock_Impl {
    impl_com_contract_default_method!(fn OnUninitialize(&self, ui64apartmentidentifier: u64););
}

impl IAppServiceConnectionExtendedExecution_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn OpenForExtendedExecutionAsync(&self, riid: *const windows_core::GUID, operation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IBufferByteAccess_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Buffer(&self) -> windows_core::Result<*mut u8>;);
}

impl ICastingController_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, castingengine: windows_core::Ref<'_, windows_core::IUnknown>, castingsource: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Connect(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Disconnect(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Advise(&self, eventhandler: windows_core::Ref<'_, ICastingEventHandler>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn UnAdvise(&self, cookie: u32) -> windows_core::Result<()>;);
}

impl ICastingEventHandler_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn OnStateChanged(&self, newstate: windows::Win32::System::WinRT::CASTING_CONNECTION_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnError(&self, errorstatus: windows::Win32::System::WinRT::CASTING_CONNECTION_ERROR_STATUS, errormessage: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl ICastingSourceInfo_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetController(&self) -> windows_core::Result<windows::Win32::System::WinRT::ICastingController>;);
    impl_com_contract_result_method!(fn GetProperties(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::INamedPropertyStore>;);
}

impl ICoreInputInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn SetInputSource(&self, value: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMessageHandled(&self, value: u8) -> windows_core::Result<()>;);
}

impl ICoreInputInterop2_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn WindowHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn ChangeHostingContext(&self, newparentwindow: windows::Win32::Foundation::HWND, newviewinstanceid: u32) -> windows_core::Result<()>;);
}

impl ICoreWindowAdapterInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn AppActivationClientAdapter(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn ApplicationViewClientAdapter(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn CoreApplicationViewClientAdapter(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn HoloViewClientAdapter(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn PositionerClientAdapter(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn SystemNavigationClientAdapter(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn TitleBarClientAdapter(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn SetWindowClientAdapter(&self, value: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl ICoreWindowComponentInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn ConfigureComponentInput(&self, hostviewinstanceid: u32, hwndhost: windows::Win32::Foundation::HWND, inputsourcevisual: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetViewInstanceId(&self) -> windows_core::Result<u32>;);
}

impl ICoreWindowInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn WindowHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn SetMessageHandled(&self, value: u8) -> windows_core::Result<()>;);
}

impl ICorrelationVectorInformation_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn LastCorrelationVectorForThread(&self) -> windows_core::Result<windows_core::HSTRING>;);
    impl_com_contract_result_method!(fn NextCorrelationVectorForThread(&self) -> windows_core::Result<windows_core::HSTRING>;);
    impl_com_contract_result_method!(fn SetNextCorrelationVectorForThread(&self, cv: &windows_core::HSTRING) -> windows_core::Result<()>;);
}

impl ICorrelationVectorSource_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CorrelationVector(&self) -> windows_core::Result<windows_core::HSTRING>;);
}

impl IDragDropManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, hwnd: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IHolographicSpaceInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateForWindow(&self, window: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, holographicspace: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IInputPaneInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, inputpane: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ILanguageExceptionErrorInfo_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetLanguageException(&self) -> windows_core::Result<windows_core::IUnknown>;);
}

impl ILanguageExceptionErrorInfo2_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetPreviousLanguageExceptionErrorInfo(&self) -> windows_core::Result<windows::Win32::System::WinRT::ILanguageExceptionErrorInfo2>;);
    impl_com_contract_result_method!(fn CapturePropagationContext(&self, languageexception: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropagationContextHead(&self) -> windows_core::Result<windows::Win32::System::WinRT::ILanguageExceptionErrorInfo2>;);
}

impl ILanguageExceptionStackBackTrace_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetStackBackTrace(&self, maxframestocapture: u32, stackbacktrace: *mut usize, framescaptured: *mut u32) -> windows_core::Result<()>;);
}

impl ILanguageExceptionTransform_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetTransformedRestrictedErrorInfo(&self) -> windows_core::Result<IRestrictedErrorInfo>;);
}

impl IMemoryBufferByteAccess_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetBuffer(&self, value: *mut *mut u8, capacity: *mut u32) -> windows_core::Result<()>;);
}

impl IMessageDispatcher_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn PumpMessages(&self) -> windows_core::Result<()>;);
}

impl IPlayToManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, playtomanager: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowPlayToUIForWindow(&self, appwindow: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
}

impl IRestrictedErrorInfo_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetErrorDetails(&self, description: *mut windows_core::BSTR, error: *mut windows_core::HRESULT, restricteddescription: *mut windows_core::BSTR, capabilitysid: *mut windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetReference(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IShareWindowCommandEventArgsInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
}

impl IShareWindowCommandSourceInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, sharewindowcommandsource: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ISpatialInteractionManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, window: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, spatialinteractionmanager: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ISystemMediaTransportControlsInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, mediatransportcontrol: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IUIViewSettingsInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, hwnd: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IUserActivityInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateSessionForWindow(&self, window: windows::Win32::Foundation::HWND, iid: *const windows_core::GUID, value: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IUserActivityRequestManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, window: windows::Win32::Foundation::HWND, iid: *const windows_core::GUID, value: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IUserActivitySourceHostInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn SetActivitySourceHost(&self, activitysourcehost: &windows_core::HSTRING) -> windows_core::Result<()>;);
}

impl IUserConsentVerifierInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn RequestVerificationForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, message: &windows_core::HSTRING, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IWeakReference_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Resolve(&self, riid: *const windows_core::GUID, objectreference: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IWeakReferenceSource_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetWeakReference(&self) -> windows_core::Result<windows::Win32::System::WinRT::IWeakReference>;);
}

impl IWebAuthenticationCoreManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn RequestTokenForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, request: windows_core::Ref<'_, windows_core::IInspectable>, riid: *const windows_core::GUID, asyncinfo: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestTokenWithWebAccountForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, request: windows_core::Ref<'_, windows_core::IInspectable>, webaccount: windows_core::Ref<'_, windows_core::IInspectable>, riid: *const windows_core::GUID, asyncinfo: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ICompositionCapabilitiesInteropFactory_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<windows::UI::Composition::CompositionCapabilities>;);
}

impl ICompositionDrawingSurfaceInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn BeginDraw(&self, updaterect: *const windows::Win32::Foundation::RECT, iid: *const windows_core::GUID, updateobject: *mut *mut core::ffi::c_void, updateoffset: *mut windows::Win32::Foundation::POINT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndDraw(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Resize(&self, sizepixels: &windows::Win32::Foundation::SIZE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Scroll(&self, scrollrect: *const windows::Win32::Foundation::RECT, cliprect: *const windows::Win32::Foundation::RECT, offsetx: i32, offsety: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResumeDraw(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SuspendDraw(&self) -> windows_core::Result<()>;);
}

impl ICompositionDrawingSurfaceInterop2_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CopySurface(&self, destinationresource: windows_core::Ref<'_, windows_core::IUnknown>, destinationoffsetx: i32, destinationoffsety: i32, sourcerectangle: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
}

impl ICompositionGraphicsDeviceInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetRenderingDevice(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn SetRenderingDevice(&self, value: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl ICompositionTextureInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetAvailableFence(&self, fencevalue: *mut u64, iid: *const windows_core::GUID, availablefence: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ICompositorDesktopInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDesktopWindowTarget(&self, hwndtarget: windows::Win32::Foundation::HWND, istopmost: windows_core::BOOL) -> windows_core::Result<windows::UI::Composition::Desktop::DesktopWindowTarget>;);
    impl_com_contract_result_method!(fn EnsureOnThread(&self, threadid: u32) -> windows_core::Result<()>;);
}

impl ICompositorInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateCompositionSurfaceForHandle(&self, swapchain: windows::Win32::Foundation::HANDLE) -> windows_core::Result<windows::UI::Composition::ICompositionSurface>;);
    impl_com_contract_result_method!(fn CreateCompositionSurfaceForSwapChain(&self, swapchain: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows::UI::Composition::ICompositionSurface>;);
    impl_com_contract_result_method!(fn CreateGraphicsDevice(&self, renderingdevice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows::UI::Composition::CompositionGraphicsDevice>;);
}

impl ICompositorInterop2_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CheckCompositionTextureSupport(&self, renderingdevice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn CreateCompositionTexture(&self, d3dtexture: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows::UI::Composition::CompositionTexture>;);
}

impl IDesktopWindowTargetInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Hwnd(&self) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
}

impl IVisualInteractionSourceInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn TryRedirectForManipulation(&self, pointerinfo: *const windows::Win32::UI::Input::Pointer::POINTER_INFO) -> windows_core::Result<()>;);
}

impl IPrintDocumentPageSource_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetPreviewPageCollection(&self, docpackagetarget: windows_core::Ref<'_, windows::Win32::Storage::Xps::Printing::IPrintDocumentPackageTarget>) -> windows_core::Result<IPrintPreviewPageCollection>;);
    impl_com_contract_result_method!(fn MakeDocument(&self, printtaskoptions: windows_core::Ref<'_, windows_core::IInspectable>, docpackagetarget: windows_core::Ref<'_, windows::Win32::Storage::Xps::Printing::IPrintDocumentPackageTarget>) -> windows_core::Result<()>;);
}

impl IPrintManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, printmanager: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowPrintUIForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IPrintPreviewPageCollection_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Paginate(&self, currentjobpage: u32, printtaskoptions: windows_core::Ref<'_, windows_core::IInspectable>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MakePage(&self, desiredjobpage: u32, width: f32, height: f32) -> windows_core::Result<()>;);
}

impl IPrintWorkflowConfigurationNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn PrinterQueue(&self) -> windows_core::Result<windows::Win32::Graphics::Printing::IPrinterQueue>;);
    impl_com_contract_result_method!(fn DriverProperties(&self) -> windows_core::Result<windows::Win32::Graphics::Printing::IPrinterPropertyBag>;);
    impl_com_contract_result_method!(fn UserProperties(&self) -> windows_core::Result<windows::Win32::Graphics::Printing::IPrinterPropertyBag>;);
}

impl IPrintWorkflowObjectModelSourceFileContentNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn StartXpsOMGeneration(&self, receiver: windows_core::Ref<'_, IPrintWorkflowXpsReceiver>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ObjectFactory(&self) -> windows_core::Result<windows::Win32::Storage::Xps::IXpsOMObjectFactory1>;);
}

impl IPrintWorkflowXpsObjectModelTargetPackageNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn DocumentPackageTarget(&self) -> windows_core::Result<windows::Win32::Storage::Xps::IXpsDocumentPackageTarget>;);
}

impl IPrintWorkflowXpsReceiver_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn SetDocumentSequencePrintTicket(&self, documentsequenceprintticket: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDocumentSequenceUri(&self, documentsequenceuri: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddDocumentData(&self, documentid: u32, documentprintticket: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, documenturi: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddPage(&self, documentid: u32, pageid: u32, pagereference: windows_core::Ref<'_, windows::Win32::Storage::Xps::IXpsOMPageReference>, pageuri: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
}

impl IPrintWorkflowXpsReceiver2_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Failed(&self, xpserror: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IPrinting3DManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, printmanager: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowPrintUIForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IProtectionPolicyManagerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn RequestAccessForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, targetidentity: &windows_core::HSTRING, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, result: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IProtectionPolicyManagerInterop2_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn RequestAccessForAppWithWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, apppackagefamilyname: &windows_core::HSTRING, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessWithAuditingInfoForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, targetidentity: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessWithMessageForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, targetidentity: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, messagefromapp: &windows_core::HSTRING, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessForAppWithAuditingInfoForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, apppackagefamilyname: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessForAppWithMessageForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, apppackagefamilyname: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, messagefromapp: &windows_core::HSTRING, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IProtectionPolicyManagerInterop3_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn RequestAccessWithBehaviorForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, targetidentity: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, messagefromapp: &windows_core::HSTRING, behavior: u32, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessForAppWithBehaviorForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceidentity: &windows_core::HSTRING, apppackagefamilyname: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, messagefromapp: &windows_core::HSTRING, behavior: u32, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessToFilesForAppForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceitemlistunk: windows_core::Ref<'_, windows_core::IUnknown>, apppackagefamilyname: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessToFilesForAppWithMessageAndBehaviorForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceitemlistunk: windows_core::Ref<'_, windows_core::IUnknown>, apppackagefamilyname: &windows_core::HSTRING, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, messagefromapp: &windows_core::HSTRING, behavior: u32, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessToFilesForProcessForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceitemlistunk: windows_core::Ref<'_, windows_core::IUnknown>, processid: u32, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestAccessToFilesForProcessWithMessageAndBehaviorForWindowAsync(&self, appwindow: windows::Win32::Foundation::HWND, sourceitemlistunk: windows_core::Ref<'_, windows_core::IUnknown>, processid: u32, auditinfounk: windows_core::Ref<'_, windows_core::IUnknown>, messagefromapp: &windows_core::HSTRING, behavior: u32, riid: *const windows_core::GUID, asyncoperation: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IHolographicCameraInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDirect3D12BackBufferResource(&self, pdevice: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Device>, ptexture2ddesc: *const windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_DESC) -> windows_core::Result<windows::Win32::Graphics::Direct3D12::ID3D12Resource>;);
    impl_com_contract_result_method!(fn CreateDirect3D12HardwareProtectedBackBufferResource(&self, pdevice: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Device>, ptexture2ddesc: *const windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_DESC, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>) -> windows_core::Result<windows::Win32::Graphics::Direct3D12::ID3D12Resource>;);
    impl_com_contract_result_method!(fn AcquireDirect3D12BufferResource(&self, presourcetoacquire: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pcommandqueue: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AcquireDirect3D12BufferResourceWithTimeout(&self, presourcetoacquire: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pcommandqueue: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>, duration: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnacquireDirect3D12BufferResource(&self, presourcetounacquire: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>) -> windows_core::Result<()>;);
}

impl IHolographicCameraRenderingParametersInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CommitDirect3D12Resource(&self, pcolorresourcetocommit: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pcolorresourcefence: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Fence>, colorresourcefencesignalvalue: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CommitDirect3D12ResourceWithDepthData(&self, pcolorresourcetocommit: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pcolorresourcefence: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Fence>, colorresourcefencesignalvalue: u64, pdepthresourcetocommit: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pdepthresourcefence: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Fence>, depthresourcefencesignalvalue: u64) -> windows_core::Result<()>;);
}

impl IHolographicQuadLayerInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDirect3D12ContentBufferResource(&self, pdevice: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Device>, ptexture2ddesc: *const windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_DESC) -> windows_core::Result<windows::Win32::Graphics::Direct3D12::ID3D12Resource>;);
    impl_com_contract_result_method!(fn CreateDirect3D12HardwareProtectedContentBufferResource(&self, pdevice: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Device>, ptexture2ddesc: *const windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_DESC, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>) -> windows_core::Result<windows::Win32::Graphics::Direct3D12::ID3D12Resource>;);
    impl_com_contract_result_method!(fn AcquireDirect3D12BufferResource(&self, presourcetoacquire: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pcommandqueue: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AcquireDirect3D12BufferResourceWithTimeout(&self, presourcetoacquire: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pcommandqueue: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>, duration: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnacquireDirect3D12BufferResource(&self, presourcetounacquire: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>) -> windows_core::Result<()>;);
}

impl IHolographicQuadLayerUpdateParametersInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CommitDirect3D12Resource(&self, pcolorresourcetocommit: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pcolorresourcefence: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Fence>, colorresourcefencesignalvalue: u64) -> windows_core::Result<()>;);
}

impl IGeometrySource2DInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetGeometry(&self) -> windows_core::Result<windows::Win32::Graphics::Direct2D::ID2D1Geometry>;);
    impl_com_contract_result_method!(fn TryGetGeometryUsingFactory(&self, factory: windows_core::Ref<'_, windows::Win32::Graphics::Direct2D::ID2D1Factory>) -> windows_core::Result<windows::Win32::Graphics::Direct2D::ID2D1Geometry>;);
}

impl IGraphicsEffectD2D1Interop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetEffectId(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetNamedPropertyMapping(&self, name: &windows_core::PCWSTR, index: *mut u32, mapping: *mut windows::Win32::System::WinRT::Graphics::Direct2D::GRAPHICS_EFFECT_PROPERTY_MAPPING) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropertyCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetProperty(&self, index: u32) -> windows_core::Result<windows::Foundation::IPropertyValue>;);
    impl_com_contract_result_method!(fn GetSource(&self, index: u32) -> windows_core::Result<windows::Graphics::Effects::IGraphicsEffectSource>;);
    impl_com_contract_result_method!(fn GetSourceCount(&self) -> windows_core::Result<u32>;);
}

impl ILearningModelDeviceFactoryNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFromD3D12CommandQueue(&self, value: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>) -> windows_core::Result<windows_core::IUnknown>;);
}

impl ILearningModelOperatorProviderNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetRegistry(&self) -> windows_core::Result<windows::Win32::AI::MachineLearning::WinML::IMLOperatorRegistry>;);
}

impl ILearningModelSessionOptionsNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn SetIntraOpNumThreadsOverride(&self, intraopnumthreads: u32) -> windows_core::Result<()>;);
}

impl ILearningModelSessionOptionsNative1_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn SetIntraOpThreadSpinning(&self, allowspinning: u8) -> windows_core::Result<()>;);
}

impl ITensorNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetBuffer(&self, value: *mut *mut u8, capacity: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetD3D12Resource(&self) -> windows_core::Result<windows::Win32::Graphics::Direct3D12::ID3D12Resource>;);
}

impl ITensorStaticsNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFromD3D12Resource(&self, value: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, shape: *mut i64, shapecount: i32, result: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IOplockBreakingHandler_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn OplockBreaking(&self) -> windows_core::Result<()>;);
}

impl IRandomAccessStreamFileAccessMode_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetMode(&self) -> windows_core::Result<u32>;);
}

impl IStorageFolderHandleAccess_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Create(&self, filename: &windows_core::PCWSTR, creationoptions: windows::Win32::System::WinRT::Storage::HANDLE_CREATION_OPTIONS, accessoptions: windows::Win32::System::WinRT::Storage::HANDLE_ACCESS_OPTIONS, sharingoptions: windows::Win32::System::WinRT::Storage::HANDLE_SHARING_OPTIONS, options: windows::Win32::System::WinRT::Storage::HANDLE_OPTIONS, oplockbreakinghandler: windows_core::Ref<'_, windows::Win32::System::WinRT::Storage::IOplockBreakingHandler>) -> windows_core::Result<windows::Win32::Foundation::HANDLE>;);
}

impl IStorageItemHandleAccess_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Create(&self, accessoptions: windows::Win32::System::WinRT::Storage::HANDLE_ACCESS_OPTIONS, sharingoptions: windows::Win32::System::WinRT::Storage::HANDLE_SHARING_OPTIONS, options: windows::Win32::System::WinRT::Storage::HANDLE_OPTIONS, oplockbreakinghandler: windows_core::Ref<'_, windows::Win32::System::WinRT::Storage::IOplockBreakingHandler>) -> windows_core::Result<windows::Win32::Foundation::HANDLE>;);
}

impl IUnbufferedFileHandleOplockCallback_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn OnBrokenCallback(&self) -> windows_core::Result<()>;);
}

impl IUnbufferedFileHandleProvider_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn OpenUnbufferedFileHandle(&self, oplockbreakcallback: windows_core::Ref<'_, windows::Win32::System::WinRT::Storage::IUnbufferedFileHandleOplockCallback>) -> windows_core::Result<usize>;);
    impl_com_contract_result_method!(fn CloseUnbufferedFileHandle(&self) -> windows_core::Result<()>;);
}

impl IWindowsDevicesAllJoynBusAttachmentFactoryInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFromWin32Handle(&self, win32handle: u64, enableaboutdata: u8, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IWindowsDevicesAllJoynBusAttachmentInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Win32Handle(&self) -> windows_core::Result<u64>;);
}

impl IWindowsDevicesAllJoynBusObjectFactoryInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFromWin32Handle(&self, win32handle: u64, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IWindowsDevicesAllJoynBusObjectInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn AddPropertyGetHandler(&self, context: *const core::ffi::c_void, interfacename: &windows_core::HSTRING, callback: isize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddPropertySetHandler(&self, context: *const core::ffi::c_void, interfacename: &windows_core::HSTRING, callback: isize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Win32Handle(&self) -> windows_core::Result<u64>;);
}

impl IAudioFrameNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetData(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IAudioFrameNativeFactory_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFromMFSample(&self, data: windows_core::Ref<'_, windows::Win32::Media::MediaFoundation::IMFSample>, forcereadonly: windows_core::BOOL, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IVideoFrameNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetData(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDevice(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IVideoFrameNativeFactory_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFromMFSample(&self, data: windows_core::Ref<'_, windows::Win32::Media::MediaFoundation::IMFSample>, subtype: *const windows_core::GUID, width: u32, height: u32, forcereadonly: windows_core::BOOL, mindisplayaperture: *const windows::Win32::Media::MediaFoundation::MFVideoArea, device: windows_core::Ref<'_, windows::Win32::Media::MediaFoundation::IMFDXGIDeviceManager>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDisplayDeviceInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateSharedHandle(&self, pobject: windows_core::Ref<'_, windows_core::IInspectable>, psecurityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES, access: u32, name: &windows_core::HSTRING) -> windows_core::Result<windows::Win32::Foundation::HANDLE>;);
    impl_com_contract_result_method!(fn OpenSharedHandle(&self, nthandle: windows::Win32::Foundation::HANDLE, riid: &windows_core::GUID) -> windows_core::Result<*mut core::ffi::c_void>;);
}

impl IDisplayPathInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateSourcePresentationHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE>;);
    impl_com_contract_result_method!(fn GetSourceId(&self) -> windows_core::Result<u32>;);
}

impl IGraphicsCaptureItemInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateForWindow(&self, window: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, result: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateForMonitor(&self, monitor: windows::Win32::Graphics::Gdi::HMONITOR, riid: *const windows_core::GUID, result: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IPdfRendererNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn RenderPageToSurface(&self, pdfpage: windows_core::Ref<'_, windows_core::IUnknown>, psurface: windows_core::Ref<'_, windows::Win32::Graphics::Dxgi::IDXGISurface>, offset: &windows::Win32::Foundation::POINT, prenderparams: *const windows::Win32::System::WinRT::Pdf::PDF_RENDER_PARAMS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RenderPageToDeviceContext(&self, pdfpage: windows_core::Ref<'_, windows_core::IUnknown>, pd2ddevicecontext: windows_core::Ref<'_, windows::Win32::Graphics::Direct2D::ID2D1DeviceContext>, prenderparams: *const windows::Win32::System::WinRT::Pdf::PDF_RENDER_PARAMS) -> windows_core::Result<()>;);
}

impl ISoftwareBitmapNative_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetData(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ISoftwareBitmapNativeFactory_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFromWICBitmap(&self, data: windows_core::Ref<'_, windows::Win32::Graphics::Imaging::IWICBitmap>, forcereadonly: windows_core::BOOL, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateFromMF2DBuffer2(&self, data: windows_core::Ref<'_, windows::Win32::Media::MediaFoundation::IMF2DBuffer2>, subtype: *const windows_core::GUID, width: u32, height: u32, forcereadonly: windows_core::BOOL, mindisplayaperture: *const windows::Win32::Media::MediaFoundation::MFVideoArea, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ICoreFrameworkInputViewInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, coreframeworkinputview: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IIsolatedEnvironmentInterop_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn GetHostHwndInterop(&self, containerhwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
}

impl IDDEInitializer_Impl for WinrtContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, fileextensionorprotocol: &windows_core::PCWSTR, method: windows::Win32::System::WinRT::Shell::CreateProcessMethod, currentdirectory: &windows_core::PCWSTR, exectarget: windows_core::Ref<'_, windows::Win32::UI::Shell::IShellItem>, site: windows_core::Ref<'_, windows_core::IUnknown>, application: &windows_core::PCWSTR, targetfile: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, verb: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

#[test]
fn winrt_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(WinrtContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<windows_core::IInspectable>();
            let mut iid_count = 0u32;
            let mut iid_values = core::ptr::null_mut::<windows_core::GUID>();
            assert_eq!(
                (interface.vtable().GetIids)(interface.as_raw(), &mut iid_count, &mut iid_values),
                windows_core::HRESULT(0)
            );
            let mut class_name = core::ptr::null_mut::<core::ffi::c_void>();
            assert_eq!(
                (interface.vtable().GetRuntimeClassName)(interface.as_raw(), &mut class_name),
                windows_core::HRESULT(0)
            );
            let mut trust_level = 0i32;
            assert_eq!(
                (interface.vtable().GetTrustLevel)(interface.as_raw(), &mut trust_level),
                windows_core::HRESULT(0)
            );
        }
        {
            let interface = object.as_interface::<IAccountsSettingsPaneInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowManageAccountsForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowAddAccountForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IActivationFactory>();
            let _ = (interface.vtable().ActivateInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAgileReference>();
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IApartmentShutdown>();
            let _ = (interface.vtable().OnUninitialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppServiceConnectionExtendedExecution>();
            let _ = (interface.vtable().OpenForExtendedExecutionAsync)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBufferByteAccess>();
            let _ = (interface.vtable().Buffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICastingController>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Connect)(interface.as_raw());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnAdvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICastingEventHandler>();
            let _ = (interface.vtable().OnStateChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICastingSourceInfo>();
            let _ = (interface.vtable().GetController)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoreInputInterop>();
            let _ = (interface.vtable().SetInputSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageHandled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoreInputInterop2>();
            let _ = (interface.vtable().WindowHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeHostingContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoreWindowAdapterInterop>();
            let _ = (interface.vtable().AppActivationClientAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationViewClientAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CoreApplicationViewClientAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HoloViewClientAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PositionerClientAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SystemNavigationClientAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TitleBarClientAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowClientAdapter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoreWindowComponentInterop>();
            let _ = (interface.vtable().ConfigureComponentInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewInstanceId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoreWindowInterop>();
            let _ = (interface.vtable().WindowHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageHandled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorrelationVectorInformation>();
            let _ = (interface.vtable().LastCorrelationVectorForThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextCorrelationVectorForThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNextCorrelationVectorForThread)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorrelationVectorSource>();
            let _ = (interface.vtable().CorrelationVector)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDragDropManagerInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHolographicSpaceInterop>();
            let _ = (interface.vtable().CreateForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInputPaneInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILanguageExceptionErrorInfo>();
            let _ = (interface.vtable().GetLanguageException)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILanguageExceptionErrorInfo2>();
            let _ = (interface.vtable().GetPreviousLanguageExceptionErrorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CapturePropagationContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropagationContextHead)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILanguageExceptionStackBackTrace>();
            let _ = (interface.vtable().GetStackBackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILanguageExceptionTransform>();
            let _ = (interface.vtable().GetTransformedRestrictedErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMemoryBufferByteAccess>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMessageDispatcher>();
            let _ = (interface.vtable().PumpMessages)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPlayToManagerInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowPlayToUIForWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRestrictedErrorInfo>();
            let _ = (interface.vtable().GetErrorDetails)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShareWindowCommandEventArgsInterop>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShareWindowCommandSourceInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialInteractionManagerInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISystemMediaTransportControlsInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIViewSettingsInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserActivityInterop>();
            let _ = (interface.vtable().CreateSessionForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserActivityRequestManagerInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserActivitySourceHostInterop>();
            let _ = (interface.vtable().SetActivitySourceHost)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserConsentVerifierInterop>();
            let _ = (interface.vtable().RequestVerificationForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWeakReference>();
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWeakReferenceSource>();
            let _ = (interface.vtable().GetWeakReference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebAuthenticationCoreManagerInterop>();
            let _ = (interface.vtable().RequestTokenForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestTokenWithWebAccountForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICompositionCapabilitiesInteropFactory>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICompositionDrawingSurfaceInterop>();
            let _ = (interface.vtable().BeginDraw)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndDraw)(interface.as_raw());
            let _ = (interface.vtable().Resize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scroll)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResumeDraw)(interface.as_raw());
            let _ = (interface.vtable().SuspendDraw)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICompositionDrawingSurfaceInterop2>();
            let _ = (interface.vtable().CopySurface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICompositionGraphicsDeviceInterop>();
            let _ = (interface.vtable().GetRenderingDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRenderingDevice)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICompositionTextureInterop>();
            let _ = (interface.vtable().GetAvailableFence)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICompositorDesktopInterop>();
            let _ = (interface.vtable().CreateDesktopWindowTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnsureOnThread)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICompositorInterop>();
            let _ = (interface.vtable().CreateCompositionSurfaceForHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateCompositionSurfaceForSwapChain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateGraphicsDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICompositorInterop2>();
            let _ = (interface.vtable().CheckCompositionTextureSupport)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateCompositionTexture)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDesktopWindowTargetInterop>();
            let _ = (interface.vtable().Hwnd)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVisualInteractionSourceInterop>();
            let _ = (interface.vtable().TryRedirectForManipulation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintDocumentPageSource>();
            let _ = (interface.vtable().GetPreviewPageCollection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MakeDocument)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintManagerInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowPrintUIForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintPreviewPageCollection>();
            let _ = (interface.vtable().Paginate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MakePage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintWorkflowConfigurationNative>();
            let _ = (interface.vtable().PrinterQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintWorkflowObjectModelSourceFileContentNative>();
            let _ = (interface.vtable().StartXpsOMGeneration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectFactory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintWorkflowXpsObjectModelTargetPackageNative>();
            let _ = (interface.vtable().DocumentPackageTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintWorkflowXpsReceiver>();
            let _ = (interface.vtable().SetDocumentSequencePrintTicket)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentSequenceUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDocumentData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintWorkflowXpsReceiver2>();
            let _ = (interface.vtable().Failed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrinting3DManagerInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowPrintUIForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProtectionPolicyManagerInterop>();
            let _ = (interface.vtable().RequestAccessForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProtectionPolicyManagerInterop2>();
            let _ = (interface.vtable().RequestAccessForAppWithWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessWithAuditingInfoForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessWithMessageForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessForAppWithAuditingInfoForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessForAppWithMessageForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProtectionPolicyManagerInterop3>();
            let _ = (interface.vtable().RequestAccessWithBehaviorForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessForAppWithBehaviorForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessToFilesForAppForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessToFilesForAppWithMessageAndBehaviorForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessToFilesForProcessForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccessToFilesForProcessWithMessageAndBehaviorForWindowAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHolographicCameraInterop>();
            let _ = (interface.vtable().CreateDirect3D12BackBufferResource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDirect3D12HardwareProtectedBackBufferResource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AcquireDirect3D12BufferResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AcquireDirect3D12BufferResourceWithTimeout)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnacquireDirect3D12BufferResource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHolographicCameraRenderingParametersInterop>();
            let _ = (interface.vtable().CommitDirect3D12Resource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CommitDirect3D12ResourceWithDepthData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHolographicQuadLayerInterop>();
            let _ = (interface.vtable().CreateDirect3D12ContentBufferResource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDirect3D12HardwareProtectedContentBufferResource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AcquireDirect3D12BufferResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AcquireDirect3D12BufferResourceWithTimeout)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnacquireDirect3D12BufferResource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHolographicQuadLayerUpdateParametersInterop>();
            let _ = (interface.vtable().CommitDirect3D12Resource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGeometrySource2DInterop>();
            let _ = (interface.vtable().GetGeometry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TryGetGeometryUsingFactory)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGraphicsEffectD2D1Interop>();
            let _ = (interface.vtable().GetEffectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNamedPropertyMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILearningModelDeviceFactoryNative>();
            let _ = (interface.vtable().CreateFromD3D12CommandQueue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILearningModelOperatorProviderNative>();
            let _ = (interface.vtable().GetRegistry)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILearningModelSessionOptionsNative>();
            let _ = (interface.vtable().SetIntraOpNumThreadsOverride)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILearningModelSessionOptionsNative1>();
            let _ = (interface.vtable().SetIntraOpThreadSpinning)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITensorNative>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetD3D12Resource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITensorStaticsNative>();
            let _ = (interface.vtable().CreateFromD3D12Resource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOplockBreakingHandler>();
            let _ = (interface.vtable().OplockBreaking)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRandomAccessStreamFileAccessMode>();
            let _ = (interface.vtable().GetMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStorageFolderHandleAccess>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStorageItemHandleAccess>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUnbufferedFileHandleOplockCallback>();
            let _ = (interface.vtable().OnBrokenCallback)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUnbufferedFileHandleProvider>();
            let _ = (interface.vtable().OpenUnbufferedFileHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseUnbufferedFileHandle)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWindowsDevicesAllJoynBusAttachmentFactoryInterop>();
            let _ = (interface.vtable().CreateFromWin32Handle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDevicesAllJoynBusAttachmentInterop>();
            let _ = (interface.vtable().Win32Handle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDevicesAllJoynBusObjectFactoryInterop>();
            let _ = (interface.vtable().CreateFromWin32Handle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDevicesAllJoynBusObjectInterop>();
            let _ = (interface.vtable().AddPropertyGetHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertySetHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Win32Handle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioFrameNative>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioFrameNativeFactory>();
            let _ = (interface.vtable().CreateFromMFSample)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVideoFrameNative>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVideoFrameNativeFactory>();
            let _ = (interface.vtable().CreateFromMFSample)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDisplayDeviceInterop>();
            let _ = (interface.vtable().CreateSharedHandle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenSharedHandle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDisplayPathInterop>();
            let _ = (interface.vtable().CreateSourcePresentationHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGraphicsCaptureItemInterop>();
            let _ = (interface.vtable().CreateForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateForMonitor)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPdfRendererNative>();
            let _ = (interface.vtable().RenderPageToSurface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenderPageToDeviceContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISoftwareBitmapNative>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISoftwareBitmapNativeFactory>();
            let _ = (interface.vtable().CreateFromWICBitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateFromMF2DBuffer2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoreFrameworkInputViewInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsolatedEnvironmentInterop>();
            let _ = (interface.vtable().GetHostHwndInterop)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDDEInitializer>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        178,
        "every cataloged Windows.Win32.System.WinRT,Windows.Win32.System.WinRT.Composition,Windows.Win32.System.WinRT.Printing,Windows.Win32.Security.EnterpriseData,Windows.Win32.System.WinRT.Holographic,Windows.Win32.System.WinRT.Graphics.Direct2D,Windows.Win32.System.WinRT.ML,Windows.Win32.System.WinRT.Storage,Windows.Win32.System.WinRT.AllJoyn,Windows.Win32.System.WinRT.Media,Windows.Win32.System.WinRT.Display,Windows.Win32.System.WinRT.Graphics.Capture,Windows.Win32.System.WinRT.Pdf,Windows.Win32.System.WinRT.Graphics.Imaging,Windows.Win32.System.WinRT.CoreInputView,Windows.Win32.System.WinRT.Isolation,Windows.Win32.System.WinRT.Shell COM method and required base vtable slot was dispatched"
    );
}
