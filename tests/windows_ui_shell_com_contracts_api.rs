#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows::Win32::UI::Shell::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    CIE4ConnectionPoint,
    IConnectionPoint,
    DFConstraint,
    IDispatch,
    Folder,
    Folder2,
    Folder3,
    FolderItem,
    FolderItem2,
    FolderItemVerb,
    FolderItemVerbs,
    FolderItems,
    FolderItems2,
    FolderItems3,
    IACList,
    IACList2,
    IAccessibilityDockingService,
    IAccessibilityDockingServiceCallback,
    IAccessibleObject,
    IActionProgress,
    IActionProgressDialog,
    IAppActivationUIInfo,
    IAppPublisher,
    IAppVisibility,
    IAppVisibilityEvents,
    IApplicationActivationManager,
    IApplicationAssociationRegistration,
    IApplicationAssociationRegistrationUI,
    IApplicationDesignModeSettings,
    IApplicationDesignModeSettings2,
    IApplicationDestinations,
    IApplicationDocumentLists,
    IAssocHandler,
    IAssocHandlerInvoker,
    IAttachmentExecute,
    IAutoComplete,
    IAutoComplete2,
    IAutoCompleteDropDown,
    IBandHost,
    IBandSite,
    IBannerNotificationHandler,
    IBanneredBar,
    IBrowserFrameOptions,
    IBrowserService,
    IBrowserService2,
    IBrowserService3,
    IBrowserService4,
    ICDBurn,
    ICDBurnExt,
    ICategorizer,
    ICategoryProvider,
    IColumnManager,
    IColumnProvider,
    ICommDlgBrowser,
    ICommDlgBrowser2,
    ICommDlgBrowser3,
    IComputerInfoChangeNotify,
    IConnectableCredentialProviderCredential,
    ICredentialProviderCredential,
    IContactManagerInterop,
    IContextMenu,
    IContextMenu2,
    IContextMenu3,
    IContextMenuCB,
    IContextMenuSite,
    ICopyHookA,
    ICopyHookW,
    ICreateProcessInputs,
    ICreatingProcess,
    ICredentialProvider,
    ICredentialProviderCredential2,
    ICredentialProviderCredentialEvents,
    ICredentialProviderCredentialEvents2,
    ICredentialProviderCredentialWithFieldOptions,
    ICredentialProviderEvents,
    ICredentialProviderFilter,
    ICredentialProviderSetUserArray,
    ICredentialProviderUser,
    ICredentialProviderUserArray,
    ICurrentWorkingDirectory,
    ICustomDestinationList,
    IDataObjectAsyncCapability,
    IDataObjectProvider,
    IDataTransferManagerInterop,
    IDefaultExtractIconInit,
    IDefaultFolderMenuInitialize,
    IDelegateFolder,
    IDeskBand,
    IDockingWindow,
    IOleWindow,
    IDeskBand2,
    IDeskBandInfo,
    IDeskBar,
    IDeskBarClient,
    IDesktopGadget,
    IDesktopWallpaper,
    IDestinationStreamFactory,
    IDocViewSite,
    IDockingWindowFrame,
    IDockingWindowSite,
    IDragSourceHelper,
    IDragSourceHelper2,
    IDropTargetHelper,
    IDynamicHWHandler,
    IEnumACString,
    IEnumString,
    IEnumAssocHandlers,
    IEnumExplorerCommand,
    IEnumExtraSearch,
    IEnumFullIDList,
    IEnumHLITEM,
    IEnumIDList,
    IEnumObjects,
    IEnumPublishedApps,
    IEnumReadyCallback,
    IEnumResources,
    IEnumShellItems,
    IEnumSyncMgrConflict,
    IEnumSyncMgrEvents,
    IEnumSyncMgrSyncItems,
    IEnumTravelLogEntry,
    IEnumerableView,
    IExecuteCommand,
    IExecuteCommandApplicationHostEnvironment,
    IExecuteCommandHost,
    IExpDispSupport,
    IExpDispSupportXP,
    IExplorerBrowser,
    IExplorerBrowserEvents,
    IExplorerCommand,
    IExplorerCommandProvider,
    IExplorerCommandState,
    IExplorerPaneVisibility,
    IExtensionServices,
    IExtractIconA,
    IExtractIconW,
    IExtractImage,
    IExtractImage2,
    IFileDialog,
    IModalWindow,
    IFileDialog2,
    IFileDialogControlEvents,
    IFileDialogCustomize,
    IFileDialogEvents,
    IFileIsInUse,
    IFileOpenDialog,
    IFileOperation,
    IFileOperation2,
    IFileOperationProgressSink,
    IFileSaveDialog,
    IFileSearchBand,
    IFileSyncMergeHandler,
    IFileSystemBindData,
    IFileSystemBindData2,
    IFolderBandPriv,
    IFolderFilter,
    IFolderFilterSite,
    IFolderView,
    IFolderView2,
    IFolderViewHost,
    IFolderViewOC,
    IFolderViewOptions,
    IFolderViewSettings,
    IFrameworkInputPane,
    IFrameworkInputPaneHandler,
    IGetServiceIds,
    IHWEventHandler,
    IHWEventHandler2,
    IHandlerActivationHost,
    IHandlerInfo,
    IHandlerInfo2,
    IHlink,
    IHlinkBrowseContext,
    IHlinkFrame,
    IHlinkSite,
    IHlinkTarget,
    IHomeGroup,
    IIOCancelInformation,
    IImageRecompress,
    IInitializeCommand,
    IInitializeNetworkFolder,
    IInitializeObject,
    IInitializeWithBindCtx,
    IInitializeWithItem,
    IInitializeWithPropertyStore,
    IInitializeWithWindow,
    IInputObject,
    IInputObject2,
    IInputObjectSite,
    IInputPaneAnimationCoordinator,
    IInputPanelConfiguration,
    IInputPanelInvocationConfiguration,
    IInsertItem,
    IItemNameLimits,
    IKnownFolder,
    IKnownFolderManager,
    ILaunchSourceAppUserModelId,
    ILaunchSourceViewSizePreference,
    ILaunchTargetMonitor,
    ILaunchTargetViewSizePreference,
    ILaunchUIContext,
    ILaunchUIContextProvider,
    IMenuBand,
    IMenuPopup,
    INameSpaceTreeAccessible,
    INameSpaceTreeControl,
    INameSpaceTreeControl2,
    INameSpaceTreeControlCustomDraw,
    INameSpaceTreeControlDropHandler,
    INameSpaceTreeControlEvents,
    INameSpaceTreeControlFolderCapabilities,
    INamedPropertyBag,
    INamespaceWalk,
    INamespaceWalkCB,
    INamespaceWalkCB2,
    INetworkFolderInternal,
    INewMenuClient,
    INewShortcutHookA,
    INewShortcutHookW,
    INewWDEvents,
    IWebWizardHost,
    INewWindowManager,
    INotifyReplica,
    IObjMgr,
    IObjectProvider,
    IObjectWithAppUserModelID,
    IObjectWithBackReferences,
    IObjectWithCancelEvent,
    IObjectWithFolderEnumMode,
    IObjectWithProgID,
    IObjectWithSelection,
    IOpenControlPanel,
    IOpenSearchSource,
    IOperationsProgressDialog,
    IPackageDebugSettings,
    IPackageDebugSettings2,
    IPackageExecutionStateChangeNotification,
    IParentAndItem,
    IParseAndCreateItem,
    IPersistFolder,
    IPersist,
    IPersistFolder2,
    IPersistFolder3,
    IPersistIDList,
    IPreviewHandler,
    IPreviewHandlerFrame,
    IPreviewHandlerVisuals,
    IPreviousVersionsInfo,
    IProfferService,
    IProgressDialog,
    IPropertyKeyStore,
    IPublishedApp,
    IShellApp,
    IPublishedApp2,
    IPublishingWizard,
    IWizardExtension,
    IQueryAssociations,
    IQueryCancelAutoPlay,
    IQueryCodePage,
    IQueryContinue,
    IQueryContinueWithStatus,
    IQueryInfo,
    IRegTreeItem,
    IRelatedItem,
    IRemoteComputer,
    IResolveShellLink,
    IResultsFolder,
    IRunnableTask,
    IScriptErrorList,
    ISearchBoxInfo,
    ISearchContext,
    ISearchFolderItemFactory,
    ISharedBitmap,
    ISharingConfigurationManager,
    IShellBrowser,
    IShellChangeNotify,
    IShellDetails,
    IShellDispatch,
    IShellDispatch2,
    IShellDispatch3,
    IShellDispatch4,
    IShellDispatch5,
    IShellDispatch6,
    IShellExtInit,
    IShellFavoritesNameSpace,
    IShellFolder,
    IShellFolder2,
    IShellFolderBand,
    IShellFolderView,
    IShellFolderViewCB,
    IShellFolderViewDual,
    IShellFolderViewDual2,
    IShellFolderViewDual3,
    IShellIcon,
    IShellIconOverlay,
    IShellIconOverlayIdentifier,
    IShellIconOverlayManager,
    IShellImageData,
    IShellImageDataAbort,
    IShellImageDataFactory,
    IShellItem,
    IShellItem2,
    IShellItemArray,
    IShellItemFilter,
    IShellItemImageFactory,
    IShellItemResources,
    IShellLibrary,
    IShellLinkA,
    IShellLinkDataList,
    IShellLinkDual,
    IShellLinkDual2,
    IShellLinkW,
    IShellMenu,
    IShellMenuCallback,
    IShellNameSpace,
    IShellPropSheetExt,
    IShellRunDll,
    IShellService,
    IShellTaskScheduler,
    IShellUIHelper,
    IShellUIHelper2,
    IShellUIHelper3,
    IShellUIHelper4,
    IShellUIHelper5,
    IShellUIHelper6,
    IShellUIHelper7,
    IShellUIHelper8,
    IShellUIHelper9,
    IShellView,
    IShellView2,
    IShellView3,
    IShellWindows,
    ISortColumnArray,
    IStartMenuPinnedList,
    IStorageProviderBanners,
    IStorageProviderCopyHook,
    IStorageProviderHandler,
    IStorageProviderPropertyHandler,
    IStreamAsync,
    IStream,
    ISequentialStream,
    IStreamUnbufferedInfo,
    ISuspensionDependencyManager,
    ISyncMgrConflict,
    ISyncMgrConflictFolder,
    ISyncMgrConflictItems,
    ISyncMgrConflictPresenter,
    ISyncMgrConflictResolutionItems,
    ISyncMgrConflictResolveInfo,
    ISyncMgrConflictStore,
    ISyncMgrControl,
    ISyncMgrEnumItems,
    ISyncMgrEvent,
    ISyncMgrEventLinkUIOperation,
    ISyncMgrUIOperation,
    ISyncMgrEventStore,
    ISyncMgrHandler,
    ISyncMgrHandlerCollection,
    ISyncMgrHandlerInfo,
    ISyncMgrRegister,
    ISyncMgrResolutionHandler,
    ISyncMgrScheduleWizardUIOperation,
    ISyncMgrSessionCreator,
    ISyncMgrSyncCallback,
    ISyncMgrSyncItem,
    ISyncMgrSyncItemContainer,
    ISyncMgrSyncItemInfo,
    ISyncMgrSyncResult,
    ISyncMgrSynchronize,
    ISyncMgrSynchronizeCallback,
    ISyncMgrSynchronizeInvoke,
    ITaskbarList,
    ITaskbarList2,
    ITaskbarList3,
    ITaskbarList4,
    IThumbnailCache,
    IThumbnailCachePrimer,
    IThumbnailCapture,
    IThumbnailHandlerFactory,
    IThumbnailProvider,
    IThumbnailSettings,
    IThumbnailStreamCache,
    ITrackShellMenu,
    ITranscodeImage,
    ITransferAdviseSink,
    ITransferDestination,
    ITransferSource,
    ITravelEntry,
    ITravelLog,
    ITravelLogClient,
    ITravelLogEntry,
    ITravelLogStg,
    ITrayDeskBand,
    IURLSearchHook,
    IURLSearchHook2,
    IUniformResourceLocatorA,
    IUniformResourceLocatorW,
    IUpdateIDList,
    IUserAccountChangeCallback,
    IUserNotification,
    IUserNotification2,
    IUserNotificationCallback,
    IVirtualDesktopManager,
    IVisualProperties,
    IWebBrowser,
    IWebBrowser2,
    IWebBrowserApp,
    IWebWizardExtension,
    IWebWizardHost2,
    IWizardSite
)]
#[derive(Default)]
struct ShellContractMock {
    invocations: AtomicUsize,
}

impl ShellContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(ShellContractMock_Impl);
impl_com_contract_istream!(ShellContractMock_Impl);
impl_com_contract_isequentialstream!(ShellContractMock_Impl);

impl CIE4ConnectionPoint_Impl for ShellContractMock_Impl {
    fn DoInvokeIE4(&self, pf: *mut windows_core::BOOL, ppv: *mut *mut core::ffi::c_void, dispid: i32, pdispparams: *mut windows::Win32::System::Com::DISPPARAMS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoInvokePIDLIE4(&self, dispid: i32, pidl: *mut Common::ITEMIDLIST, fcancancel: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConnectionPoint_Impl for ShellContractMock_Impl {
    fn GetConnectionInterface(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetConnectionPointContainer(&self) -> windows_core::Result<IConnectionPointContainer> {
        self.not_implemented()
    }
    fn Advise(&self, punksink: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumConnections(&self) -> windows_core::Result<IEnumConnections> {
        self.not_implemented()
    }
}

impl DFConstraint_Impl for ShellContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl Folder_Impl for ShellContractMock_Impl {
    fn Title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn ParentFolder(&self) -> windows_core::Result<Folder> {
        self.not_implemented()
    }
    fn Items(&self) -> windows_core::Result<FolderItems> {
        self.not_implemented()
    }
    fn ParseName(&self, bname: &windows_core::BSTR) -> windows_core::Result<FolderItem> {
        self.not_implemented()
    }
    fn NewFolder(&self, bname: &windows_core::BSTR, voptions: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveHere(&self, vitem: &windows::Win32::System::Variant::VARIANT, voptions: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyHere(&self, vitem: &windows::Win32::System::Variant::VARIANT, voptions: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDetailsOf(&self, vitem: &windows::Win32::System::Variant::VARIANT, icolumn: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl Folder2_Impl for ShellContractMock_Impl {
    fn Self_(&self) -> windows_core::Result<FolderItem> {
        self.not_implemented()
    }
    fn OfflineStatus(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Synchronize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HaveToShowWebViewBarricade(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DismissedWebViewBarricade(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl Folder3_Impl for ShellContractMock_Impl {
    fn ShowWebViewBarricade(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowWebViewBarricade(&self, bshowwebviewbarricade: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl FolderItem_Impl for ShellContractMock_Impl {
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bs: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetLink(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetFolder(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn IsLink(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsFolder(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsFileSystem(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsBrowsable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ModifyDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetModifyDate(&self, dt: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Verbs(&self) -> windows_core::Result<FolderItemVerbs> {
        self.not_implemented()
    }
    fn InvokeVerb(&self, vverb: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl FolderItem2_Impl for ShellContractMock_Impl {
    fn InvokeVerbEx(&self, vverb: &windows::Win32::System::Variant::VARIANT, vargs: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtendedProperty(&self, bstrpropname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl FolderItemVerb_Impl for ShellContractMock_Impl {
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DoIt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl FolderItemVerbs_Impl for ShellContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Item(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<FolderItemVerb> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl FolderItems_Impl for ShellContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Item(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<FolderItem> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl FolderItems2_Impl for ShellContractMock_Impl {
    fn InvokeVerbEx(&self, vverb: &windows::Win32::System::Variant::VARIANT, vargs: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl FolderItems3_Impl for ShellContractMock_Impl {
    fn Filter(&self, grfflags: i32, bstrfilespec: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Verbs(&self) -> windows_core::Result<FolderItemVerbs> {
        self.not_implemented()
    }
}

impl IACList_Impl for ShellContractMock_Impl {
    fn Expand(&self, pszexpand: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IACList2_Impl for ShellContractMock_Impl {
    fn SetOptions(&self, dwflag: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAccessibilityDockingService_Impl for ShellContractMock_Impl {
    fn GetAvailableSize(&self, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR, pcxfixed: *mut u32, pcymax: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DockWindow(&self, hwnd: windows::Win32::Foundation::HWND, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR, cyrequested: u32, pcallback: windows_core::Ref<'_, IAccessibilityDockingServiceCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UndockWindow(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccessibilityDockingServiceCallback_Impl for ShellContractMock_Impl {
    fn Undocked(&self, undockreason: UNDOCK_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccessibleObject_Impl for ShellContractMock_Impl {
    fn SetAccessibleName(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActionProgress_Impl for ShellContractMock_Impl {
    fn Begin(&self, action: SPACTION, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateProgress(&self, ulcompleted: u64, ultotal: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateText(&self, sptext: SPTEXT, psztext: &windows_core::PCWSTR, fmaycompact: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryCancel(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ResetCancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActionProgressDialog_Impl for ShellContractMock_Impl {
    fn Initialize(&self, flags: u32, psztitle: &windows_core::PCWSTR, pszcancel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAppActivationUIInfo_Impl for ShellContractMock_Impl {
    fn GetMonitor(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HMONITOR> {
        self.not_implemented()
    }
    fn GetInvokePoint(&self) -> windows_core::Result<windows::Win32::Foundation::POINT> {
        self.not_implemented()
    }
    fn GetShowCommand(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetShowUI(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetKeyState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAppPublisher_Impl for ShellContractMock_Impl {
    fn GetNumberOfCategories(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCategories(&self) -> windows_core::Result<APPCATEGORYINFOLIST> {
        self.not_implemented()
    }
    fn GetNumberOfApps(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumApps(&self, pappcategoryid: *const windows_core::GUID) -> windows_core::Result<IEnumPublishedApps> {
        self.not_implemented()
    }
}

impl IAppVisibility_Impl for ShellContractMock_Impl {
    fn GetAppVisibilityOnMonitor(&self, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<MONITOR_APP_VISIBILITY> {
        self.not_implemented()
    }
    fn IsLauncherVisible(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Advise(&self, pcallback: windows_core::Ref<'_, IAppVisibilityEvents>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAppVisibilityEvents_Impl for ShellContractMock_Impl {
    fn AppVisibilityOnMonitorChanged(&self, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR, previousmode: MONITOR_APP_VISIBILITY, currentmode: MONITOR_APP_VISIBILITY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LauncherVisibilityChange(&self, currentvisiblestate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IApplicationActivationManager_Impl for ShellContractMock_Impl {
    fn ActivateApplication(&self, appusermodelid: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, options: ACTIVATEOPTIONS) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ActivateForFile(&self, appusermodelid: &windows_core::PCWSTR, itemarray: windows_core::Ref<'_, IShellItemArray>, verb: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ActivateForProtocol(&self, appusermodelid: &windows_core::PCWSTR, itemarray: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IApplicationAssociationRegistration_Impl for ShellContractMock_Impl {
    fn QueryCurrentDefault(&self, pszquery: &windows_core::PCWSTR, atquerytype: ASSOCIATIONTYPE, alquerylevel: ASSOCIATIONLEVEL) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn QueryAppIsDefault(&self, pszquery: &windows_core::PCWSTR, atquerytype: ASSOCIATIONTYPE, alquerylevel: ASSOCIATIONLEVEL, pszappregistryname: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn QueryAppIsDefaultAll(&self, alquerylevel: ASSOCIATIONLEVEL, pszappregistryname: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAppAsDefault(&self, pszappregistryname: &windows_core::PCWSTR, pszset: &windows_core::PCWSTR, atsettype: ASSOCIATIONTYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAppAsDefaultAll(&self, pszappregistryname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearUserAssociations(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IApplicationAssociationRegistrationUI_Impl for ShellContractMock_Impl {
    fn LaunchAdvancedAssociationUI(&self, pszappregistryname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IApplicationDesignModeSettings_Impl for ShellContractMock_Impl {
    fn SetNativeDisplaySize(&self, nativedisplaysizepixels: &windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScaleFactor(&self, scalefactor: Common::DEVICE_SCALE_FACTOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetApplicationViewState(&self, viewstate: APPLICATION_VIEW_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ComputeApplicationSize(&self) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
    fn IsApplicationViewStateSupported(&self, viewstate: APPLICATION_VIEW_STATE, nativedisplaysizepixels: &windows::Win32::Foundation::SIZE, scalefactor: Common::DEVICE_SCALE_FACTOR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn TriggerEdgeGesture(&self, edgegesturekind: EDGE_GESTURE_KIND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IApplicationDesignModeSettings2_Impl for ShellContractMock_Impl {
    fn SetNativeDisplayOrientation(&self, nativedisplayorientation: NATIVE_DISPLAY_ORIENTATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetApplicationViewOrientation(&self, vieworientation: APPLICATION_VIEW_ORIENTATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdjacentDisplayEdges(&self, adjacentdisplayedges: ADJACENT_DISPLAY_EDGES) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIsOnLockScreen(&self, isonlockscreen: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetApplicationViewMinWidth(&self, viewminwidth: APPLICATION_VIEW_MIN_WIDTH) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationSizeBounds(&self, minapplicationsizepixels: *mut windows::Win32::Foundation::SIZE, maxapplicationsizepixels: *mut windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationViewOrientation(&self, applicationsizepixels: &windows::Win32::Foundation::SIZE) -> windows_core::Result<APPLICATION_VIEW_ORIENTATION> {
        self.not_implemented()
    }
}

impl IApplicationDestinations_Impl for ShellContractMock_Impl {
    fn SetAppID(&self, pszappid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveDestination(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllDestinations(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IApplicationDocumentLists_Impl for ShellContractMock_Impl {
    fn SetAppID(&self, pszappid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetList(&self, listtype: APPDOCLISTTYPE, citemsdesired: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAssocHandler_Impl for ShellContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetUIName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetIconLocation(&self, ppszpath: *mut windows_core::PWSTR, pindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRecommended(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn MakeDefault(&self, pszdescription: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invoke(&self, pdo: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateInvoker(&self, pdo: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<IAssocHandlerInvoker> {
        self.not_implemented()
    }
}

impl IAssocHandlerInvoker_Impl for ShellContractMock_Impl {
    fn SupportsSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invoke(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAttachmentExecute_Impl for ShellContractMock_Impl {
    fn SetClientTitle(&self, psztitle: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLocalPath(&self, pszlocalpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFileName(&self, pszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSource(&self, pszsource: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReferrer(&self, pszreferrer: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckPolicy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Prompt(&self, hwnd: windows::Win32::Foundation::HWND, prompt: ATTACHMENT_PROMPT) -> windows_core::Result<ATTACHMENT_ACTION> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, hwnd: windows::Win32::Foundation::HWND, pszverb: &windows_core::PCWSTR, phprocess: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveWithUI(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearClientState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAutoComplete_Impl for ShellContractMock_Impl {
    fn Init(&self, hwndedit: windows::Win32::Foundation::HWND, punkacl: windows_core::Ref<'_, windows_core::IUnknown>, pwszregkeypath: &windows_core::PCWSTR, pwszquickcomplete: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAutoComplete2_Impl for ShellContractMock_Impl {
    fn SetOptions(&self, dwflag: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAutoCompleteDropDown_Impl for ShellContractMock_Impl {
    fn GetDropDownStatus(&self, pdwflags: *mut u32, ppwszstring: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetEnumerator(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBandHost_Impl for ShellContractMock_Impl {
    fn CreateBand(&self, rclsidband: *const windows_core::GUID, favailable: windows_core::BOOL, fvisible: windows_core::BOOL, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBandAvailability(&self, rclsidband: *const windows_core::GUID, favailable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyBand(&self, rclsidband: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBandSite_Impl for ShellContractMock_Impl {
    fn AddBand(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumBands(&self, uband: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn QueryBand(&self, dwbandid: u32, ppstb: windows_core::OutRef<'_, IDeskBand>, pdwstate: *mut u32, pszname: windows_core::PWSTR, cchname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBandState(&self, dwbandid: u32, dwmask: u32, dwstate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveBand(&self, dwbandid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBandObject(&self, dwbandid: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBandSiteInfo(&self, pbsinfo: *const BANDSITEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBandSiteInfo(&self, pbsinfo: *mut BANDSITEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBannerNotificationHandler_Impl for ShellContractMock_Impl {
    fn OnBannerEvent(&self, notification: *const BANNER_NOTIFICATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBanneredBar_Impl for ShellContractMock_Impl {
    fn SetIconSize(&self, iicon: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBitmap(&self, hbitmap: windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBitmap(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP> {
        self.not_implemented()
    }
}

impl IBrowserFrameOptions_Impl for ShellContractMock_Impl {
    fn GetFrameOptions(&self, dwmask: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBrowserService_Impl for ShellContractMock_Impl {
    fn GetParentSite(&self) -> windows_core::Result<windows::Win32::System::Ole::IOleInPlaceSite> {
        self.not_implemented()
    }
    fn SetTitle(&self, psv: windows_core::Ref<'_, IShellView>, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTitle(&self, psv: windows_core::Ref<'_, IShellView>, pszname: windows_core::PWSTR, cchname: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOleObject(&self) -> windows_core::Result<windows::Win32::System::Ole::IOleObject> {
        self.not_implemented()
    }
    fn GetTravelLog(&self) -> windows_core::Result<ITravelLog> {
        self.not_implemented()
    }
    fn ShowControlWindow(&self, id: u32, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsControlWindowShown(&self, id: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IEGetDisplayName(&self, pidl: *const Common::ITEMIDLIST, pwszname: windows_core::PWSTR, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IEParseDisplayName(&self, uicp: u32, pwszpath: &windows_core::PCWSTR) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn DisplayParseError(&self, hres: windows_core::HRESULT, pwszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NavigateToPidl(&self, pidl: *const Common::ITEMIDLIST, grfhlnf: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNavigateState(&self, bnstate: BNSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNavigateState(&self) -> windows_core::Result<BNSTATE> {
        self.not_implemented()
    }
    fn NotifyRedirect(&self, psv: windows_core::Ref<'_, IShellView>, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn UpdateWindowList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateBackForwardState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, dwflags: u32, dwflagmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CanNavigateNow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPidl(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn SetReferrer(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBrowserIndex(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetBrowserByIndex(&self, dwid: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetHistoryObject(&self, ppole: windows_core::OutRef<'_, windows::Win32::System::Ole::IOleObject>, pstm: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>, ppbc: windows_core::OutRef<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHistoryObject(&self, pole: windows_core::Ref<'_, windows::Win32::System::Ole::IOleObject>, fislocalanchor: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CacheOLEServer(&self, pole: windows_core::Ref<'_, windows::Win32::System::Ole::IOleObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSetCodePage(&self, pvarin: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn OnHttpEquiv(&self, psv: windows_core::Ref<'_, IShellView>, fdone: windows_core::BOOL, pvarargin: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetPalette(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HPALETTE> {
        self.not_implemented()
    }
    fn RegisterWindow(&self, fforceregister: windows_core::BOOL, swc: ShellWindowTypeConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBrowserService2_Impl for ShellContractMock_Impl {
    fn WndProcBS(&self, hwnd: windows::Win32::Foundation::HWND, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetAsDefFolderSettings(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewRect(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn OnSize(&self, wparam: windows::Win32::Foundation::WPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCreate(&self, pcs: *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCommand(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn OnDestroy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNotify(&self, pnm: *const windows::Win32::UI::Controls::NMHDR) -> windows::Win32::Foundation::LRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn OnSetFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFrameWindowActivateBS(&self, factive: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseShellView(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivatePendingView(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateViewWindow(&self, psvnew: windows_core::Ref<'_, IShellView>, psvold: windows_core::Ref<'_, IShellView>, prcview: *const windows::Win32::Foundation::RECT) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn CreateBrowserPropSheetExt(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn GetBaseBrowserData(&self) -> windows_core::Result<*mut BASEBROWSERDATALH> {
        self.not_implemented()
    }
    fn PutBaseBrowserData(&self) -> *mut BASEBROWSERDATALH {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn InitializeTravelLog(&self, ptl: windows_core::Ref<'_, ITravelLog>, dw: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTopBrowser(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Offline(&self, icmd: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowViewResize(&self, f: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActivateState(&self, u: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateSecureLockIcon(&self, esecurelock: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDownloadManager(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeTransitionSite(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _Initialize(&self, hwnd: windows::Win32::Foundation::HWND, pauto: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _CancelPendingNavigationAsync(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _CancelPendingView(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _MaySaveChanges(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _PauseOrResumeView(&self, fpaused: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _DisableModeless(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NavigateToPidl2(&self, pidl: *const Common::ITEMIDLIST, grfhlnf: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _TryShell2Rename(&self, psv: windows_core::Ref<'_, IShellView>, pidlnew: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _SwitchActivationNow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _ExecChildren(&self, punkbar: windows_core::Ref<'_, windows_core::IUnknown>, fbroadcast: windows_core::BOOL, pguidcmdgroup: *const windows_core::GUID, ncmdid: u32, ncmdexecopt: u32, pvarargin: *const windows::Win32::System::Variant::VARIANT, pvarargout: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _SendChildren(&self, hwndbar: windows::Win32::Foundation::HWND, fbroadcast: windows_core::BOOL, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolderSetData(&self, pfsd: *mut FOLDERSETDATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _OnFocusChange(&self, itb: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn v_ShowHideChildWindows(&self, fchildonly: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _get_itbLastFocus(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn _put_itbLastFocus(&self, itblastfocus: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _UIActivateView(&self, ustate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _GetViewBorderRect(&self, prc: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _UpdateViewRectSize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _ResizeNextBorder(&self, itb: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _ResizeView(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _GetEffectiveClientArea(&self, lprectborder: *mut windows::Win32::Foundation::RECT, hmon: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn v_GetViewStream(&self, pidl: *mut Common::ITEMIDLIST, grfmode: u32, pwszname: &windows_core::PCWSTR) -> Option<windows::Win32::System::Com::IStream> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ForwardViewMsg(&self, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetAcceleratorMenu(&self, hacc: windows::Win32::UI::WindowsAndMessaging::HACCEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _GetToolbarCount(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn _GetToolbarItem(&self, itb: i32) -> *mut TOOLBARITEM {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn _SaveToolbars(&self, pstm: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _LoadToolbars(&self, pstm: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _CloseAndReleaseToolbars(&self, fclose: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn v_MayGetNextToolbarFocus(&self, lpmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG, itbnext: u32, citb: i32, pptbi: *mut *mut TOOLBARITEM, phwnd: *mut windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _ResizeNextBorderHelper(&self, itb: u32, busehmonitor: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _FindTBar(&self, punksrc: windows_core::Ref<'_, windows_core::IUnknown>) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn _SetFocus(&self, ptbi: *const TOOLBARITEM, hwnd: windows::Win32::Foundation::HWND, lpmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn v_MayTranslateAccelerator(&self, pmsg: *mut windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _GetBorderDWHelper(&self, punksrc: windows_core::Ref<'_, windows_core::IUnknown>, lprectborder: *mut windows::Win32::Foundation::RECT, busehmonitor: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn v_CheckZoneCrossing(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBrowserService3_Impl for ShellContractMock_Impl {
    fn _PositionViewWindow(&self, hwnd: windows::Win32::Foundation::HWND, prc: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IEParseDisplayNameEx(&self, uicp: u32, pwszpath: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
}

impl IBrowserService4_Impl for ShellContractMock_Impl {
    fn ActivateView(&self, fpendingview: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveViewState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _ResizeAllBorders(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICDBurn_Impl for ShellContractMock_Impl {
    fn GetRecorderDriveLetter(&self, pszdrive: windows_core::PWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Burn(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasRecordableDrive(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ICDBurnExt_Impl for ShellContractMock_Impl {
    fn GetSupportedActionTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ICategorizer_Impl for ShellContractMock_Impl {
    fn GetDescription(&self, pszdesc: windows_core::PWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCategory(&self, cidl: u32, apidl: *const *const Common::ITEMIDLIST, rgcategoryids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCategoryInfo(&self, dwcategoryid: u32, pci: *mut CATEGORY_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompareCategory(&self, csfflags: CATSORT_FLAGS, dwcategoryid1: u32, dwcategoryid2: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICategoryProvider_Impl for ShellContractMock_Impl {
    fn CanCategorizeOnSCID(&self, pscid: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultCategory(&self, pguid: *mut windows_core::GUID, pscid: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCategoryForSCID(&self, pscid: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn EnumCategories(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumGUID> {
        self.not_implemented()
    }
    fn GetCategoryName(&self, pguid: *const windows_core::GUID, pszname: windows_core::PWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateCategory(&self, pguid: *const windows_core::GUID, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IColumnManager_Impl for ShellContractMock_Impl {
    fn SetColumnInfo(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY, pcmci: *const CM_COLUMNINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnInfo(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY, pcmci: *mut CM_COLUMNINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnCount(&self, dwflags: CM_ENUM_FLAGS) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetColumns(&self, dwflags: CM_ENUM_FLAGS, rgkeyorder: *mut windows::Win32::Foundation::PROPERTYKEY, ccolumns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetColumns(&self, rgkeyorder: *const windows::Win32::Foundation::PROPERTYKEY, cvisible: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IColumnProvider_Impl for ShellContractMock_Impl {
    fn Initialize(&self, psci: *const SHCOLUMNINIT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnInfo(&self, dwindex: u32, psci: *mut SHCOLUMNINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemData(&self, pscid: *const windows::Win32::Foundation::PROPERTYKEY, pscd: *const SHCOLUMNDATA) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICommDlgBrowser_Impl for ShellContractMock_Impl {
    fn OnDefaultCommand(&self, ppshv: windows_core::Ref<'_, IShellView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStateChange(&self, ppshv: windows_core::Ref<'_, IShellView>, uchange: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncludeObject(&self, ppshv: windows_core::Ref<'_, IShellView>, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommDlgBrowser2_Impl for ShellContractMock_Impl {
    fn Notify(&self, ppshv: windows_core::Ref<'_, IShellView>, dwnotifytype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultMenuText(&self, ppshv: windows_core::Ref<'_, IShellView>, psztext: windows_core::PWSTR, cchmax: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ICommDlgBrowser3_Impl for ShellContractMock_Impl {
    fn OnColumnClicked(&self, ppshv: windows_core::Ref<'_, IShellView>, icolumn: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentFilter(&self, pszfilespec: windows_core::PWSTR, cchfilespec: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPreViewCreated(&self, ppshv: windows_core::Ref<'_, IShellView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComputerInfoChangeNotify_Impl for ShellContractMock_Impl {
    fn ComputerInfoChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConnectableCredentialProviderCredential_Impl for ShellContractMock_Impl {
    fn Connect(&self, pqcws: windows_core::Ref<'_, IQueryContinueWithStatus>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICredentialProviderCredential_Impl for ShellContractMock_Impl {
    fn Advise(&self, pcpce: windows_core::Ref<'_, ICredentialProviderCredentialEvents>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnAdvise(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSelected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetDeselected(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldState(&self, dwfieldid: u32, pcpfs: *mut CREDENTIAL_PROVIDER_FIELD_STATE, pcpfis: *mut CREDENTIAL_PROVIDER_FIELD_INTERACTIVE_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringValue(&self, dwfieldid: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetBitmapValue(&self, dwfieldid: u32) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP> {
        self.not_implemented()
    }
    fn GetCheckboxValue(&self, dwfieldid: u32, pbchecked: *mut windows_core::BOOL, ppszlabel: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubmitButtonValue(&self, dwfieldid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetComboBoxValueCount(&self, dwfieldid: u32, pcitems: *mut u32, pdwselecteditem: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComboBoxValueAt(&self, dwfieldid: u32, dwitem: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetStringValue(&self, dwfieldid: u32, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCheckboxValue(&self, dwfieldid: u32, bchecked: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetComboBoxSelectedValue(&self, dwfieldid: u32, dwselecteditem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommandLinkClicked(&self, dwfieldid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSerialization(&self, pcpgsr: *mut CREDENTIAL_PROVIDER_GET_SERIALIZATION_RESPONSE, pcpcs: *mut CREDENTIAL_PROVIDER_CREDENTIAL_SERIALIZATION, ppszoptionalstatustext: *mut windows_core::PWSTR, pcpsioptionalstatusicon: *mut CREDENTIAL_PROVIDER_STATUS_ICON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportResult(&self, ntsstatus: windows::Win32::Foundation::NTSTATUS, ntssubstatus: windows::Win32::Foundation::NTSTATUS, ppszoptionalstatustext: *mut windows_core::PWSTR, pcpsioptionalstatusicon: *mut CREDENTIAL_PROVIDER_STATUS_ICON) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContactManagerInterop_Impl for ShellContractMock_Impl {
    fn ShowContactCardForWindow(&self, appwindow: windows::Win32::Foundation::HWND, contact: windows_core::Ref<'_, windows_core::IUnknown>, selection: *const windows::Win32::Foundation::RECT, preferredplacement: FLYOUT_PLACEMENT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextMenu_Impl for ShellContractMock_Impl {
    fn QueryContextMenu(&self, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, indexmenu: u32, idcmdfirst: u32, idcmdlast: u32, uflags: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn InvokeCommand(&self, pici: *const CMINVOKECOMMANDINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCommandString(&self, idcmd: usize, utype: u32, preserved: *const u32, pszname: windows_core::PSTR, cchmax: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextMenu2_Impl for ShellContractMock_Impl {
    fn HandleMenuMsg(&self, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextMenu3_Impl for ShellContractMock_Impl {
    fn HandleMenuMsg2(&self, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM, plresult: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextMenuCB_Impl for ShellContractMock_Impl {
    fn CallBack(&self, psf: windows_core::Ref<'_, IShellFolder>, hwndowner: windows::Win32::Foundation::HWND, pdtobj: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextMenuSite_Impl for ShellContractMock_Impl {
    fn DoContextMenuPopup(&self, punkcontextmenu: windows_core::Ref<'_, windows_core::IUnknown>, fflags: u32, pt: &windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICopyHookA_Impl for ShellContractMock_Impl {
    fn CopyCallback(&self, hwnd: windows::Win32::Foundation::HWND, wfunc: u32, wflags: u32, pszsrcfile: &windows_core::PCSTR, dwsrcattribs: u32, pszdestfile: &windows_core::PCSTR, dwdestattribs: u32) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ICopyHookW_Impl for ShellContractMock_Impl {
    fn CopyCallback(&self, hwnd: windows::Win32::Foundation::HWND, wfunc: u32, wflags: u32, pszsrcfile: &windows_core::PCWSTR, dwsrcattribs: u32, pszdestfile: &windows_core::PCWSTR, dwdestattribs: u32) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ICreateProcessInputs_Impl for ShellContractMock_Impl {
    fn GetCreateFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCreateFlags(&self, dwcreationflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddCreateFlags(&self, dwcreationflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHotKey(&self, whotkey: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStartupFlags(&self, dwstartupinfoflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTitle(&self, psztitle: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnvironmentVariable(&self, pszname: &windows_core::PCWSTR, pszvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreatingProcess_Impl for ShellContractMock_Impl {
    fn OnCreating(&self, pcpi: windows_core::Ref<'_, ICreateProcessInputs>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICredentialProvider_Impl for ShellContractMock_Impl {
    fn SetUsageScenario(&self, cpus: CREDENTIAL_PROVIDER_USAGE_SCENARIO, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSerialization(&self, pcpcs: *const CREDENTIAL_PROVIDER_CREDENTIAL_SERIALIZATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Advise(&self, pcpe: windows_core::Ref<'_, ICredentialProviderEvents>, upadvisecontext: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnAdvise(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldDescriptorCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldDescriptorAt(&self, dwindex: u32) -> windows_core::Result<*mut CREDENTIAL_PROVIDER_FIELD_DESCRIPTOR> {
        self.not_implemented()
    }
    fn GetCredentialCount(&self, pdwcount: *mut u32, pdwdefault: *mut u32, pbautologonwithdefault: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCredentialAt(&self, dwindex: u32) -> windows_core::Result<ICredentialProviderCredential> {
        self.not_implemented()
    }
}

impl ICredentialProviderCredential2_Impl for ShellContractMock_Impl {
    fn GetUserSid(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ICredentialProviderCredentialEvents_Impl for ShellContractMock_Impl {
    fn SetFieldState(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, cpfs: CREDENTIAL_PROVIDER_FIELD_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFieldInteractiveState(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, cpfis: CREDENTIAL_PROVIDER_FIELD_INTERACTIVE_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFieldString(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFieldCheckbox(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, bchecked: windows_core::BOOL, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFieldBitmap(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, hbmp: windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFieldComboBoxSelectedItem(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, dwselecteditem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteFieldComboBoxItem(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, dwitem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendFieldComboBoxItem(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, pszitem: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFieldSubmitButton(&self, pcpc: windows_core::Ref<'_, ICredentialProviderCredential>, dwfieldid: u32, dwadjacentto: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCreatingWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
}

impl ICredentialProviderCredentialEvents2_Impl for ShellContractMock_Impl {
    fn BeginFieldUpdates(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndFieldUpdates(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFieldOptions(&self, credential: windows_core::Ref<'_, ICredentialProviderCredential>, fieldid: u32, options: CREDENTIAL_PROVIDER_CREDENTIAL_FIELD_OPTIONS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICredentialProviderCredentialWithFieldOptions_Impl for ShellContractMock_Impl {
    fn GetFieldOptions(&self, fieldid: u32) -> windows_core::Result<CREDENTIAL_PROVIDER_CREDENTIAL_FIELD_OPTIONS> {
        self.not_implemented()
    }
}

impl ICredentialProviderEvents_Impl for ShellContractMock_Impl {
    fn CredentialsChanged(&self, upadvisecontext: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICredentialProviderFilter_Impl for ShellContractMock_Impl {
    fn Filter(&self, cpus: CREDENTIAL_PROVIDER_USAGE_SCENARIO, dwflags: u32, rgclsidproviders: *const windows_core::GUID, rgballow: *mut windows_core::BOOL, cproviders: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateRemoteCredential(&self, pcpcsin: *const CREDENTIAL_PROVIDER_CREDENTIAL_SERIALIZATION, pcpcsout: *mut CREDENTIAL_PROVIDER_CREDENTIAL_SERIALIZATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICredentialProviderSetUserArray_Impl for ShellContractMock_Impl {
    fn SetUserArray(&self, users: windows_core::Ref<'_, ICredentialProviderUserArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICredentialProviderUser_Impl for ShellContractMock_Impl {
    fn GetSid(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetProviderID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetStringValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
}

impl ICredentialProviderUserArray_Impl for ShellContractMock_Impl {
    fn SetProviderFilter(&self, guidprovidertofilterto: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAccountOptions(&self) -> windows_core::Result<CREDENTIAL_PROVIDER_ACCOUNT_OPTIONS> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, userindex: u32) -> windows_core::Result<ICredentialProviderUser> {
        self.not_implemented()
    }
}

impl ICurrentWorkingDirectory_Impl for ShellContractMock_Impl {
    fn GetDirectory(&self, pwzpath: windows_core::PWSTR, cchsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDirectory(&self, pwzpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICustomDestinationList_Impl for ShellContractMock_Impl {
    fn SetAppID(&self, pszappid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginList(&self, pcminslots: *mut u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendCategory(&self, pszcategory: &windows_core::PCWSTR, poa: windows_core::Ref<'_, Common::IObjectArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendKnownCategory(&self, category: KNOWNDESTCATEGORY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddUserTasks(&self, poa: windows_core::Ref<'_, Common::IObjectArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRemovedDestinations(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteList(&self, pszappid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataObjectAsyncCapability_Impl for ShellContractMock_Impl {
    fn SetAsyncMode(&self, fdoopasync: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAsyncMode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn StartOperation(&self, pbcreserved: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InOperation(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn EndOperation(&self, hresult: windows_core::HRESULT, pbcreserved: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, dweffects: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataObjectProvider_Impl for ShellContractMock_Impl {
    fn GetDataObject(&self) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn SetDataObject(&self, dataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataTransferManagerInterop_Impl for ShellContractMock_Impl {
    fn GetForWindow(&self, appwindow: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, datatransfermanager: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowShareUIForWindow(&self, appwindow: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDefaultExtractIconInit_Impl for ShellContractMock_Impl {
    fn SetFlags(&self, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKey(&self, hkey: windows::Win32::System::Registry::HKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNormalIcon(&self, pszfile: &windows_core::PCWSTR, iicon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOpenIcon(&self, pszfile: &windows_core::PCWSTR, iicon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetShortcutIcon(&self, pszfile: &windows_core::PCWSTR, iicon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultIcon(&self, pszfile: &windows_core::PCWSTR, iicon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDefaultFolderMenuInitialize_Impl for ShellContractMock_Impl {
    fn Initialize(&self, hwnd: windows::Win32::Foundation::HWND, pcmcb: windows_core::Ref<'_, IContextMenuCB>, pidlfolder: *const Common::ITEMIDLIST, psf: windows_core::Ref<'_, IShellFolder>, cidl: u32, apidl: *const *const Common::ITEMIDLIST, punkassociation: windows_core::Ref<'_, windows_core::IUnknown>, ckeys: u32, akeys: *const windows::Win32::System::Registry::HKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMenuRestrictions(&self, dfmrvalues: DEFAULT_FOLDER_MENU_RESTRICTIONS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMenuRestrictions(&self, dfmrmask: DEFAULT_FOLDER_MENU_RESTRICTIONS) -> windows_core::Result<DEFAULT_FOLDER_MENU_RESTRICTIONS> {
        self.not_implemented()
    }
    fn SetHandlerClsid(&self, rclsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDelegateFolder_Impl for ShellContractMock_Impl {
    fn SetItemAlloc(&self, pmalloc: windows_core::Ref<'_, windows::Win32::System::Com::IMalloc>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDeskBand_Impl for ShellContractMock_Impl {
    fn GetBandInfo(&self, dwbandid: u32, dwviewmode: u32, pdbi: *mut DESKBANDINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDockingWindow_Impl for ShellContractMock_Impl {
    fn ShowDW(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseDW(&self, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResizeBorderDW(&self, prcborder: *const windows::Win32::Foundation::RECT, punktoolbarsite: windows_core::Ref<'_, windows_core::IUnknown>, freserved: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleWindow_Impl for ShellContractMock_Impl {
    fn GetWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn ContextSensitiveHelp(&self, fentermode: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDeskBand2_Impl for ShellContractMock_Impl {
    fn CanRenderComposited(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetCompositionState(&self, fcompositionenabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCompositionState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IDeskBandInfo_Impl for ShellContractMock_Impl {
    fn GetDefaultBandWidth(&self, dwbandid: u32, dwviewmode: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDeskBar_Impl for ShellContractMock_Impl {
    fn SetClient(&self, punkclient: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClient(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn OnPosRectChangeDB(&self, prc: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDeskBarClient_Impl for ShellContractMock_Impl {
    fn SetDeskBarSite(&self, punksite: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetModeDBC(&self, dwmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UIActivateDBC(&self, dwstate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSize(&self, dwwhich: u32) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
}

impl IDesktopGadget_Impl for ShellContractMock_Impl {
    fn RunGadget(&self, gadgetpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDesktopWallpaper_Impl for ShellContractMock_Impl {
    fn SetWallpaper(&self, monitorid: &windows_core::PCWSTR, wallpaper: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWallpaper(&self, monitorid: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetMonitorDevicePathAt(&self, monitorindex: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetMonitorDevicePathCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMonitorRECT(&self, monitorid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SetBackgroundColor(&self, color: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackgroundColor(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
    fn SetPosition(&self, position: DESKTOP_WALLPAPER_POSITION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPosition(&self) -> windows_core::Result<DESKTOP_WALLPAPER_POSITION> {
        self.not_implemented()
    }
    fn SetSlideshow(&self, items: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSlideshow(&self) -> windows_core::Result<IShellItemArray> {
        self.not_implemented()
    }
    fn SetSlideshowOptions(&self, options: DESKTOP_SLIDESHOW_OPTIONS, slideshowtick: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSlideshowOptions(&self, options: *mut DESKTOP_SLIDESHOW_OPTIONS, slideshowtick: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdvanceSlideshow(&self, monitorid: &windows_core::PCWSTR, direction: DESKTOP_SLIDESHOW_DIRECTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<DESKTOP_SLIDESHOW_STATE> {
        self.not_implemented()
    }
    fn Enable(&self, enable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDestinationStreamFactory_Impl for ShellContractMock_Impl {
    fn GetDestinationStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IDocViewSite_Impl for ShellContractMock_Impl {
    fn OnSetTitle(&self, pvtitle: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDockingWindowFrame_Impl for ShellContractMock_Impl {
    fn AddToolbar(&self, punksrc: windows_core::Ref<'_, windows_core::IUnknown>, pwszitem: &windows_core::PCWSTR, dwaddflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveToolbar(&self, punksrc: windows_core::Ref<'_, windows_core::IUnknown>, dwremoveflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindToolbar(&self, pwszitem: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDockingWindowSite_Impl for ShellContractMock_Impl {
    fn GetBorderDW(&self, punkobj: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn RequestBorderSpaceDW(&self, punkobj: windows_core::Ref<'_, windows_core::IUnknown>, pbw: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBorderSpaceDW(&self, punkobj: windows_core::Ref<'_, windows_core::IUnknown>, pbw: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDragSourceHelper_Impl for ShellContractMock_Impl {
    fn InitializeFromBitmap(&self, pshdi: *const SHDRAGIMAGE, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromWindow(&self, hwnd: windows::Win32::Foundation::HWND, ppt: *const windows::Win32::Foundation::POINT, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDragSourceHelper2_Impl for ShellContractMock_Impl {
    fn SetFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDropTargetHelper_Impl for ShellContractMock_Impl {
    fn DragEnter(&self, hwndtarget: windows::Win32::Foundation::HWND, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, ppt: *const windows::Win32::Foundation::POINT, dweffect: windows::Win32::System::Ole::DROPEFFECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DragLeave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DragOver(&self, ppt: *const windows::Win32::Foundation::POINT, dweffect: windows::Win32::System::Ole::DROPEFFECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Drop(&self, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, ppt: *const windows::Win32::Foundation::POINT, dweffect: windows::Win32::System::Ole::DROPEFFECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Show(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDynamicHWHandler_Impl for ShellContractMock_Impl {
    fn GetDynamicInfo(&self, pszdeviceid: &windows_core::PCWSTR, dwcontenttype: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IEnumACString_Impl for ShellContractMock_Impl {
    fn NextItem(&self, pszurl: windows_core::PWSTR, cchmax: u32, pulsortindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnumOptions(&self, dwoptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumString_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut windows_core::PWSTR, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumString> {
        self.not_implemented()
    }
}

impl IEnumAssocHandlers_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IAssocHandler>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumExplorerCommand_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, puicommand: *mut Option<IExplorerCommand>, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumExplorerCommand> {
        self.not_implemented()
    }
}

impl IEnumExtraSearch_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut EXTRASEARCH, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumExtraSearch> {
        self.not_implemented()
    }
}

impl IEnumFullIDList_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut *mut Common::ITEMIDLIST, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumFullIDList> {
        self.not_implemented()
    }
}

impl IEnumHLITEM_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut HLITEM, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumHLITEM> {
        self.not_implemented()
    }
}

impl IEnumIDList_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut *mut Common::ITEMIDLIST, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Clone(&self, ppenum: windows_core::OutRef<'_, IEnumIDList>) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IEnumObjects_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, riid: *const windows_core::GUID, rgelt: *mut *mut core::ffi::c_void, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumObjects> {
        self.not_implemented()
    }
}

impl IEnumPublishedApps_Impl for ShellContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPublishedApp> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumReadyCallback_Impl for ShellContractMock_Impl {
    fn EnumReady(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumResources_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, psir: *mut SHELL_ITEM_RESOURCE, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumResources> {
        self.not_implemented()
    }
}

impl IEnumShellItems_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IShellItem>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumShellItems> {
        self.not_implemented()
    }
}

impl IEnumSyncMgrConflict_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<ISyncMgrConflict>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSyncMgrConflict> {
        self.not_implemented()
    }
}

impl IEnumSyncMgrEvents_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<ISyncMgrEvent>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSyncMgrEvents> {
        self.not_implemented()
    }
}

impl IEnumSyncMgrSyncItems_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<ISyncMgrSyncItem>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSyncMgrSyncItems> {
        self.not_implemented()
    }
}

impl IEnumTravelLogEntry_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<ITravelLogEntry>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumTravelLogEntry> {
        self.not_implemented()
    }
}

impl IEnumerableView_Impl for ShellContractMock_Impl {
    fn SetEnumReadyCallback(&self, percb: windows_core::Ref<'_, IEnumReadyCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateEnumIDListFromContents(&self, pidlfolder: *const Common::ITEMIDLIST, dwenumflags: u32) -> windows_core::Result<IEnumIDList> {
        self.not_implemented()
    }
}

impl IExecuteCommand_Impl for ShellContractMock_Impl {
    fn SetKeyState(&self, grfkeystate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetParameters(&self, pszparameters: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPosition(&self, pt: &windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetShowWindow(&self, nshow: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNoShowUI(&self, fnoshowui: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDirectory(&self, pszdirectory: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExecuteCommandApplicationHostEnvironment_Impl for ShellContractMock_Impl {
    fn GetValue(&self) -> windows_core::Result<AHE_TYPE> {
        self.not_implemented()
    }
}

impl IExecuteCommandHost_Impl for ShellContractMock_Impl {
    fn GetUIMode(&self) -> windows_core::Result<EC_HOST_UI_MODE> {
        self.not_implemented()
    }
}

impl IExpDispSupport_Impl for ShellContractMock_Impl {
    fn FindConnectionPoint(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::IConnectionPoint> {
        self.not_implemented()
    }
    fn OnTranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG, grfmodifiers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInvoke(&self, dispidmember: i32, iid: *const windows_core::GUID, lcid: u32, wflags: u16, pdispparams: *const windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExpDispSupportXP_Impl for ShellContractMock_Impl {
    fn FindCIE4ConnectionPoint(&self, riid: *const windows_core::GUID) -> windows_core::Result<CIE4ConnectionPoint> {
        self.not_implemented()
    }
    fn OnTranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG, grfmodifiers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInvoke(&self, dispidmember: i32, iid: *const windows_core::GUID, lcid: u32, wflags: u16, pdispparams: *const windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExplorerBrowser_Impl for ShellContractMock_Impl {
    fn Initialize(&self, hwndparent: windows::Win32::Foundation::HWND, prc: *const windows::Win32::Foundation::RECT, pfs: *const FOLDERSETTINGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destroy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRect(&self, phdwp: *mut windows::Win32::UI::WindowsAndMessaging::HDWP, rcbrowser: &windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropertyBag(&self, pszpropertybag: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEmptyText(&self, pszemptytext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFolderSettings(&self, pfs: *const FOLDERSETTINGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Advise(&self, psbe: windows_core::Ref<'_, IExplorerBrowserEvents>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOptions(&self, dwflag: EXPLORER_BROWSER_OPTIONS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self) -> windows_core::Result<EXPLORER_BROWSER_OPTIONS> {
        self.not_implemented()
    }
    fn BrowseToIDList(&self, pidl: *const Common::ITEMIDLIST, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BrowseToObject(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillFromObject(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: EXPLORER_BROWSER_FILL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentView(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExplorerBrowserEvents_Impl for ShellContractMock_Impl {
    fn OnNavigationPending(&self, pidlfolder: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnViewCreated(&self, psv: windows_core::Ref<'_, IShellView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNavigationComplete(&self, pidlfolder: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNavigationFailed(&self, pidlfolder: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExplorerCommand_Impl for ShellContractMock_Impl {
    fn GetTitle(&self, psiitemarray: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetIcon(&self, psiitemarray: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetToolTip(&self, psiitemarray: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetCanonicalName(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetState(&self, psiitemarray: windows_core::Ref<'_, IShellItemArray>, foktobeslow: windows_core::BOOL) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Invoke(&self, psiitemarray: windows_core::Ref<'_, IShellItemArray>, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumSubCommands(&self) -> windows_core::Result<IEnumExplorerCommand> {
        self.not_implemented()
    }
}

impl IExplorerCommandProvider_Impl for ShellContractMock_Impl {
    fn GetCommands(&self, punksite: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCommand(&self, rguidcommandid: *const windows_core::GUID, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExplorerCommandState_Impl for ShellContractMock_Impl {
    fn GetState(&self, psiitemarray: windows_core::Ref<'_, IShellItemArray>, foktobeslow: windows_core::BOOL) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IExplorerPaneVisibility_Impl for ShellContractMock_Impl {
    fn GetPaneState(&self, ep: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IExtensionServices_Impl for ShellContractMock_Impl {
    fn SetAdditionalHeaders(&self, pwzadditionalheaders: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAuthenticateData(&self, phwnd: windows::Win32::Foundation::HWND, pwzusername: &windows_core::PCWSTR, pwzpassword: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExtractIconA_Impl for ShellContractMock_Impl {
    fn GetIconLocation(&self, uflags: u32, psziconfile: windows_core::PSTR, cchmax: u32, piindex: *mut i32, pwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Extract(&self, pszfile: &windows_core::PCSTR, niconindex: u32, phiconlarge: *mut windows::Win32::UI::WindowsAndMessaging::HICON, phiconsmall: *mut windows::Win32::UI::WindowsAndMessaging::HICON, niconsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExtractIconW_Impl for ShellContractMock_Impl {
    fn GetIconLocation(&self, uflags: u32, psziconfile: windows_core::PWSTR, cchmax: u32, piindex: *mut i32, pwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Extract(&self, pszfile: &windows_core::PCWSTR, niconindex: u32, phiconlarge: *mut windows::Win32::UI::WindowsAndMessaging::HICON, phiconsmall: *mut windows::Win32::UI::WindowsAndMessaging::HICON, niconsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExtractImage_Impl for ShellContractMock_Impl {
    fn GetLocation(&self, pszpathbuffer: windows_core::PWSTR, cch: u32, pdwpriority: *mut u32, prgsize: *const windows::Win32::Foundation::SIZE, dwrecclrdepth: u32, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Extract(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP> {
        self.not_implemented()
    }
}

impl IExtractImage2_Impl for ShellContractMock_Impl {
    fn GetDateStamp(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
}

impl IFileDialog_Impl for ShellContractMock_Impl {
    fn SetFileTypes(&self, cfiletypes: u32, rgfilterspec: *const Common::COMDLG_FILTERSPEC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFileTypeIndex(&self, ifiletype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileTypeIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Advise(&self, pfde: windows_core::Ref<'_, IFileDialogEvents>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOptions(&self, fos: FILEOPENDIALOGOPTIONS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self) -> windows_core::Result<FILEOPENDIALOGOPTIONS> {
        self.not_implemented()
    }
    fn SetDefaultFolder(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFolder(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolder(&self) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn GetCurrentSelection(&self) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn SetFileName(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetTitle(&self, psztitle: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOkButtonLabel(&self, psztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFileNameLabel(&self, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResult(&self) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn AddPlace(&self, psi: windows_core::Ref<'_, IShellItem>, fdap: FDAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultExtension(&self, pszdefaultextension: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearClientData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFilter(&self, pfilter: windows_core::Ref<'_, IShellItemFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IModalWindow_Impl for ShellContractMock_Impl {
    fn Show(&self, hwndowner: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileDialog2_Impl for ShellContractMock_Impl {
    fn SetCancelButtonLabel(&self, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNavigationRoot(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileDialogControlEvents_Impl for ShellContractMock_Impl {
    fn OnItemSelected(&self, pfdc: windows_core::Ref<'_, IFileDialogCustomize>, dwidctl: u32, dwiditem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnButtonClicked(&self, pfdc: windows_core::Ref<'_, IFileDialogCustomize>, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCheckButtonToggled(&self, pfdc: windows_core::Ref<'_, IFileDialogCustomize>, dwidctl: u32, bchecked: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnControlActivating(&self, pfdc: windows_core::Ref<'_, IFileDialogCustomize>, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileDialogCustomize_Impl for ShellContractMock_Impl {
    fn EnableOpenDropDown(&self, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMenu(&self, dwidctl: u32, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPushButton(&self, dwidctl: u32, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddComboBox(&self, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRadioButtonList(&self, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddCheckButton(&self, dwidctl: u32, pszlabel: &windows_core::PCWSTR, bchecked: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEditBox(&self, dwidctl: u32, psztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSeparator(&self, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddText(&self, dwidctl: u32, psztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetControlLabel(&self, dwidctl: u32, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetControlState(&self, dwidctl: u32) -> windows_core::Result<CDCONTROLSTATEF> {
        self.not_implemented()
    }
    fn SetControlState(&self, dwidctl: u32, dwstate: CDCONTROLSTATEF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEditBoxText(&self, dwidctl: u32) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn SetEditBoxText(&self, dwidctl: u32, psztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCheckButtonState(&self, dwidctl: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetCheckButtonState(&self, dwidctl: u32, bchecked: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddControlItem(&self, dwidctl: u32, dwiditem: u32, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveControlItem(&self, dwidctl: u32, dwiditem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllControlItems(&self, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetControlItemState(&self, dwidctl: u32, dwiditem: u32) -> windows_core::Result<CDCONTROLSTATEF> {
        self.not_implemented()
    }
    fn SetControlItemState(&self, dwidctl: u32, dwiditem: u32, dwstate: CDCONTROLSTATEF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelectedControlItem(&self, dwidctl: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSelectedControlItem(&self, dwidctl: u32, dwiditem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartVisualGroup(&self, dwidctl: u32, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndVisualGroup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MakeProminent(&self, dwidctl: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetControlItemText(&self, dwidctl: u32, dwiditem: u32, pszlabel: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileDialogEvents_Impl for ShellContractMock_Impl {
    fn OnFileOk(&self, pfd: windows_core::Ref<'_, IFileDialog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFolderChanging(&self, pfd: windows_core::Ref<'_, IFileDialog>, psifolder: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFolderChange(&self, pfd: windows_core::Ref<'_, IFileDialog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSelectionChange(&self, pfd: windows_core::Ref<'_, IFileDialog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnShareViolation(&self, pfd: windows_core::Ref<'_, IFileDialog>, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<FDE_SHAREVIOLATION_RESPONSE> {
        self.not_implemented()
    }
    fn OnTypeChange(&self, pfd: windows_core::Ref<'_, IFileDialog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOverwrite(&self, pfd: windows_core::Ref<'_, IFileDialog>, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<FDE_OVERWRITE_RESPONSE> {
        self.not_implemented()
    }
}

impl IFileIsInUse_Impl for ShellContractMock_Impl {
    fn GetAppName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetUsage(&self) -> windows_core::Result<FILE_USAGE_TYPE> {
        self.not_implemented()
    }
    fn GetCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSwitchToHWND(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn CloseFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileOpenDialog_Impl for ShellContractMock_Impl {
    fn GetResults(&self) -> windows_core::Result<IShellItemArray> {
        self.not_implemented()
    }
    fn GetSelectedItems(&self) -> windows_core::Result<IShellItemArray> {
        self.not_implemented()
    }
}

impl IFileOperation_Impl for ShellContractMock_Impl {
    fn Advise(&self, pfops: windows_core::Ref<'_, IFileOperationProgressSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOperationFlags(&self, dwoperationflags: FILEOPERATION_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProgressMessage(&self, pszmessage: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProgressDialog(&self, popd: windows_core::Ref<'_, IOperationsProgressDialog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperties(&self, pproparray: windows_core::Ref<'_, PropertiesSystem::IPropertyChangeArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOwnerWindow(&self, hwndowner: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyPropertiesToItem(&self, psiitem: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyPropertiesToItems(&self, punkitems: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenameItem(&self, psiitem: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, pfopsitem: windows_core::Ref<'_, IFileOperationProgressSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenameItems(&self, punkitems: windows_core::Ref<'_, windows_core::IUnknown>, psznewname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveItem(&self, psiitem: windows_core::Ref<'_, IShellItem>, psidestinationfolder: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, pfopsitem: windows_core::Ref<'_, IFileOperationProgressSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveItems(&self, punkitems: windows_core::Ref<'_, windows_core::IUnknown>, psidestinationfolder: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyItem(&self, psiitem: windows_core::Ref<'_, IShellItem>, psidestinationfolder: windows_core::Ref<'_, IShellItem>, pszcopyname: &windows_core::PCWSTR, pfopsitem: windows_core::Ref<'_, IFileOperationProgressSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyItems(&self, punkitems: windows_core::Ref<'_, windows_core::IUnknown>, psidestinationfolder: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteItem(&self, psiitem: windows_core::Ref<'_, IShellItem>, pfopsitem: windows_core::Ref<'_, IFileOperationProgressSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteItems(&self, punkitems: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NewItem(&self, psidestinationfolder: windows_core::Ref<'_, IShellItem>, dwfileattributes: u32, pszname: &windows_core::PCWSTR, psztemplatename: &windows_core::PCWSTR, pfopsitem: windows_core::Ref<'_, IFileOperationProgressSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PerformOperations(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAnyOperationsAborted(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IFileOperation2_Impl for ShellContractMock_Impl {
    fn SetOperationFlags2(&self, operationflags2: FILE_OPERATION_FLAGS2) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileOperationProgressSink_Impl for ShellContractMock_Impl {
    fn StartOperations(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinishOperations(&self, hrresult: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreRenameItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostRenameItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, hrrename: windows_core::HRESULT, psinewlycreated: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreMoveItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>, psidestinationfolder: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostMoveItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>, psidestinationfolder: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, hrmove: windows_core::HRESULT, psinewlycreated: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreCopyItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>, psidestinationfolder: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostCopyItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>, psidestinationfolder: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, hrcopy: windows_core::HRESULT, psinewlycreated: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreDeleteItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostDeleteItem(&self, dwflags: u32, psiitem: windows_core::Ref<'_, IShellItem>, hrdelete: windows_core::HRESULT, psinewlycreated: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreNewItem(&self, dwflags: u32, psidestinationfolder: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostNewItem(&self, dwflags: u32, psidestinationfolder: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, psztemplatename: &windows_core::PCWSTR, dwfileattributes: u32, hrnew: windows_core::HRESULT, psinewitem: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateProgress(&self, iworktotal: u32, iworksofar: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetTimer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseTimer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumeTimer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileSaveDialog_Impl for ShellContractMock_Impl {
    fn SetSaveAsItem(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperties(&self, pstore: windows_core::Ref<'_, PropertiesSystem::IPropertyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCollectedProperties(&self, plist: windows_core::Ref<'_, PropertiesSystem::IPropertyDescriptionList>, fappenddefault: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperties(&self) -> windows_core::Result<PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn ApplyProperties(&self, psi: windows_core::Ref<'_, IShellItem>, pstore: windows_core::Ref<'_, PropertiesSystem::IPropertyStore>, hwnd: windows::Win32::Foundation::HWND, psink: windows_core::Ref<'_, IFileOperationProgressSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileSearchBand_Impl for ShellContractMock_Impl {
    fn SetFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSearchParameters(&self, pbstrsearchid: *const windows_core::BSTR, bnavtoresults: windows::Win32::Foundation::VARIANT_BOOL, pvarscope: *const windows::Win32::System::Variant::VARIANT, pvarqueryfile: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SearchID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Scope(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn QueryFile(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IFileSyncMergeHandler_Impl for ShellContractMock_Impl {
    fn Merge(&self, localfilepath: &windows_core::PCWSTR, serverfilepath: &windows_core::PCWSTR) -> windows_core::Result<MERGE_UPDATE_STATUS> {
        self.not_implemented()
    }
    fn ShowResolveConflictUIAsync(&self, localfilepath: &windows_core::PCWSTR, monitortodisplayon: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileSystemBindData_Impl for ShellContractMock_Impl {
    fn SetFindData(&self, pfd: *const windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFindData(&self, pfd: *mut windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileSystemBindData2_Impl for ShellContractMock_Impl {
    fn SetFileID(&self, lifileid: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileID(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetJunctionCLSID(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetJunctionCLSID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IFolderBandPriv_Impl for ShellContractMock_Impl {
    fn SetCascade(&self, fcascade: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAccelerators(&self, faccelerators: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNoIcons(&self, fnoicons: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNoText(&self, fnotext: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderFilter_Impl for ShellContractMock_Impl {
    fn ShouldShow(&self, psf: windows_core::Ref<'_, IShellFolder>, pidlfolder: *const Common::ITEMIDLIST, pidlitem: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumFlags(&self, psf: windows_core::Ref<'_, IShellFolder>, pidlfolder: *const Common::ITEMIDLIST, phwnd: *mut windows::Win32::Foundation::HWND, pgrfflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderFilterSite_Impl for ShellContractMock_Impl {
    fn SetFilter(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderView_Impl for ShellContractMock_Impl {
    fn GetCurrentViewMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentViewMode(&self, viewmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolder(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Item(&self, iitemindex: i32) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn ItemCount(&self, uflags: &_SVGIO) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Items(&self, uflags: &_SVGIO, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelectionMarkedItem(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetFocusedItem(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetItemPosition(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<windows::Win32::Foundation::POINT> {
        self.not_implemented()
    }
    fn GetSpacing(&self, ppt: *mut windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultSpacing(&self) -> windows_core::Result<windows::Win32::Foundation::POINT> {
        self.not_implemented()
    }
    fn GetAutoArrange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectItem(&self, iitem: i32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectAndPositionItems(&self, cidl: u32, apidl: *const *const Common::ITEMIDLIST, apt: *const windows::Win32::Foundation::POINT, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderView2_Impl for ShellContractMock_Impl {
    fn SetGroupBy(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, fascending: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGroupBy(&self, pkey: *mut windows::Win32::Foundation::PROPERTYKEY, pfascending: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetViewProperty(&self, pidl: *const Common::ITEMIDLIST, propkey: *const windows::Win32::Foundation::PROPERTYKEY, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewProperty(&self, pidl: *const Common::ITEMIDLIST, propkey: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetTileViewProperties(&self, pidl: *const Common::ITEMIDLIST, pszproplist: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExtendedTileViewProperties(&self, pidl: *const Common::ITEMIDLIST, pszproplist: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetText(&self, itype: FVTEXTTYPE, pwsztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentFolderFlags(&self, dwmask: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentFolderFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSortColumnCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSortColumns(&self, rgsortcolumns: *const SORTCOLUMN, ccolumns: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSortColumns(&self, rgsortcolumns: *mut SORTCOLUMN, ccolumns: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItem(&self, iitem: i32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVisibleItem(&self, istart: i32, fprevious: windows_core::BOOL) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetSelectedItem(&self, istart: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetSelection(&self, fnoneimpliesfolder: windows_core::BOOL) -> windows_core::Result<IShellItemArray> {
        self.not_implemented()
    }
    fn GetSelectionState(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn InvokeVerbOnSelection(&self, pszverb: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetViewModeAndIconSize(&self, uviewmode: FOLDERVIEWMODE, iimagesize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewModeAndIconSize(&self, puviewmode: *mut FOLDERVIEWMODE, piimagesize: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGroupSubsetCount(&self, cvisiblerows: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGroupSubsetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRedraw(&self, fredrawon: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsMoveInSameFolder(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoRename(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderViewHost_Impl for ShellContractMock_Impl {
    fn Initialize(&self, hwndparent: windows::Win32::Foundation::HWND, pdo: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, prc: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderViewOC_Impl for ShellContractMock_Impl {
    fn SetFolderView(&self, pdisp: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderViewOptions_Impl for ShellContractMock_Impl {
    fn SetFolderViewOptions(&self, fvomask: FOLDERVIEWOPTIONS, fvoflags: FOLDERVIEWOPTIONS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolderViewOptions(&self) -> windows_core::Result<FOLDERVIEWOPTIONS> {
        self.not_implemented()
    }
}

impl IFolderViewSettings_Impl for ShellContractMock_Impl {
    fn GetColumnPropertyList(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGroupByProperty(&self, pkey: *mut windows::Win32::Foundation::PROPERTYKEY, pfgroupascending: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewMode(&self) -> windows_core::Result<FOLDERLOGICALVIEWMODE> {
        self.not_implemented()
    }
    fn GetIconSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFolderFlags(&self, pfoldermask: *mut FOLDERFLAGS, pfolderflags: *mut FOLDERFLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSortColumns(&self, rgsortcolumns: *mut SORTCOLUMN, ccolumnsin: u32, pccolumnsout: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGroupSubsetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IFrameworkInputPane_Impl for ShellContractMock_Impl {
    fn Advise(&self, pwindow: windows_core::Ref<'_, windows_core::IUnknown>, phandler: windows_core::Ref<'_, IFrameworkInputPaneHandler>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AdviseWithHWND(&self, hwnd: windows::Win32::Foundation::HWND, phandler: windows_core::Ref<'_, IFrameworkInputPaneHandler>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Location(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
}

impl IFrameworkInputPaneHandler_Impl for ShellContractMock_Impl {
    fn Showing(&self, prcinputpanescreenlocation: *const windows::Win32::Foundation::RECT, fensurefocusedelementinview: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hiding(&self, fensurefocusedelementinview: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGetServiceIds_Impl for ShellContractMock_Impl {
    fn GetServiceIds(&self, serviceidcount: *mut u32, serviceids: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHWEventHandler_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pszparams: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleEvent(&self, pszdeviceid: &windows_core::PCWSTR, pszaltdeviceid: &windows_core::PCWSTR, pszeventtype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleEventWithContent(&self, pszdeviceid: &windows_core::PCWSTR, pszaltdeviceid: &windows_core::PCWSTR, pszeventtype: &windows_core::PCWSTR, pszcontenttypehandler: &windows_core::PCWSTR, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHWEventHandler2_Impl for ShellContractMock_Impl {
    fn HandleEventWithHWND(&self, pszdeviceid: &windows_core::PCWSTR, pszaltdeviceid: &windows_core::PCWSTR, pszeventtype: &windows_core::PCWSTR, hwndowner: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHandlerActivationHost_Impl for ShellContractMock_Impl {
    fn BeforeCoCreateInstance(&self, clsidhandler: *const windows_core::GUID, itemsbeingactivated: windows_core::Ref<'_, IShellItemArray>, handlerinfo: windows_core::Ref<'_, IHandlerInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeforeCreateProcess(&self, applicationpath: &windows_core::PCWSTR, commandline: &windows_core::PCWSTR, handlerinfo: windows_core::Ref<'_, IHandlerInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHandlerInfo_Impl for ShellContractMock_Impl {
    fn GetApplicationDisplayName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetApplicationPublisher(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetApplicationIconReference(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IHandlerInfo2_Impl for ShellContractMock_Impl {
    fn GetApplicationId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IHlink_Impl for ShellContractMock_Impl {
    fn SetHlinkSite(&self, pihlsite: windows_core::Ref<'_, IHlinkSite>, dwsitedata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHlinkSite(&self, ppihlsite: windows_core::OutRef<'_, IHlinkSite>, pdwsitedata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMonikerReference(&self, grfhlsetf: u32, pimktarget: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pwzlocation: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMonikerReference(&self, dwwhichref: u32, ppimktarget: windows_core::OutRef<'_, windows::Win32::System::Com::IMoniker>, ppwzlocation: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStringReference(&self, grfhlsetf: u32, pwztarget: &windows_core::PCWSTR, pwzlocation: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringReference(&self, dwwhichref: u32, ppwztarget: *mut windows_core::PWSTR, ppwzlocation: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFriendlyName(&self, pwzfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFriendlyName(&self, grfhlfnamef: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetTargetFrameName(&self, pwztargetframename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTargetFrameName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetMiscStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Navigate(&self, grfhlnf: u32, pibc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pibsc: windows_core::Ref<'_, windows::Win32::System::Com::IBindStatusCallback>, pihlbc: windows_core::Ref<'_, IHlinkBrowseContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdditionalParams(&self, pwzadditionalparams: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdditionalParams(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IHlinkBrowseContext_Impl for ShellContractMock_Impl {
    fn Register(&self, reserved: u32, piunk: windows_core::Ref<'_, windows_core::IUnknown>, pimk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetObject(&self, pimk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, fbindifrootregistered: windows_core::BOOL) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Revoke(&self, dwregister: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBrowseWindowInfo(&self, phlbwi: *const HLBWINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBrowseWindowInfo(&self, phlbwi: *mut HLBWINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInitialHlink(&self, pimktarget: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pwzlocation: &windows_core::PCWSTR, pwzfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNavigateHlink(&self, grfhlnf: u32, pimktarget: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pwzlocation: &windows_core::PCWSTR, pwzfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UpdateHlink(&self, uhlid: u32, pimktarget: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pwzlocation: &windows_core::PCWSTR, pwzfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumNavigationStack(&self, dwreserved: u32, grfhlfnamef: u32) -> windows_core::Result<IEnumHLITEM> {
        self.not_implemented()
    }
    fn QueryHlink(&self, grfhlqf: u32, uhlid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHlink(&self, uhlid: u32) -> windows_core::Result<IHlink> {
        self.not_implemented()
    }
    fn SetCurrentHlink(&self, uhlid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self, piunkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Close(&self, reserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHlinkFrame_Impl for ShellContractMock_Impl {
    fn SetBrowseContext(&self, pihlbc: windows_core::Ref<'_, IHlinkBrowseContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBrowseContext(&self) -> windows_core::Result<IHlinkBrowseContext> {
        self.not_implemented()
    }
    fn Navigate(&self, grfhlnf: u32, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pibsc: windows_core::Ref<'_, windows::Win32::System::Com::IBindStatusCallback>, pihlnavigate: windows_core::Ref<'_, IHlink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNavigate(&self, grfhlnf: u32, pimktarget: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pwzlocation: &windows_core::PCWSTR, pwzfriendlyname: &windows_core::PCWSTR, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateHlink(&self, uhlid: u32, pimktarget: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pwzlocation: &windows_core::PCWSTR, pwzfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHlinkSite_Impl for ShellContractMock_Impl {
    fn QueryService(&self, dwsitedata: u32, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetMoniker(&self, dwsitedata: u32, dwassign: u32, dwwhich: u32) -> windows_core::Result<windows::Win32::System::Com::IMoniker> {
        self.not_implemented()
    }
    fn ReadyToNavigate(&self, dwsitedata: u32, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNavigationComplete(&self, dwsitedata: u32, dwreserved: u32, hrerror: windows_core::HRESULT, pwzerror: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHlinkTarget_Impl for ShellContractMock_Impl {
    fn SetBrowseContext(&self, pihlbc: windows_core::Ref<'_, IHlinkBrowseContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBrowseContext(&self) -> windows_core::Result<IHlinkBrowseContext> {
        self.not_implemented()
    }
    fn Navigate(&self, grfhlnf: u32, pwzjumplocation: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMoniker(&self, pwzlocation: &windows_core::PCWSTR, dwassign: u32) -> windows_core::Result<windows::Win32::System::Com::IMoniker> {
        self.not_implemented()
    }
    fn GetFriendlyName(&self, pwzlocation: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IHomeGroup_Impl for ShellContractMock_Impl {
    fn IsMember(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ShowSharingWizard(&self, owner: windows::Win32::Foundation::HWND) -> windows_core::Result<HOMEGROUPSHARINGCHOICES> {
        self.not_implemented()
    }
}

impl IIOCancelInformation_Impl for ShellContractMock_Impl {
    fn SetCancelInformation(&self, dwthreadid: u32, umsgcancel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCancelInformation(&self, pdwthreadid: *mut u32, pumsgcancel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IImageRecompress_Impl for ShellContractMock_Impl {
    fn RecompressImage(&self, psi: windows_core::Ref<'_, IShellItem>, cx: i32, cy: i32, iquality: i32, pstg: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IInitializeCommand_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pszcommandname: &windows_core::PCWSTR, ppb: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IPropertyBag>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInitializeNetworkFolder_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pidl: *const Common::ITEMIDLIST, pidltarget: *const Common::ITEMIDLIST, udisplaytype: u32, pszresname: &windows_core::PCWSTR, pszprovider: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInitializeObject_Impl for ShellContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInitializeWithBindCtx_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInitializeWithItem_Impl for ShellContractMock_Impl {
    fn Initialize(&self, psi: windows_core::Ref<'_, IShellItem>, grfmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInitializeWithPropertyStore_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pps: windows_core::Ref<'_, PropertiesSystem::IPropertyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInitializeWithWindow_Impl for ShellContractMock_Impl {
    fn Initialize(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInputObject_Impl for ShellContractMock_Impl {
    fn UIActivateIO(&self, factivate: windows_core::BOOL, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasFocusIO(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateAcceleratorIO(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInputObject2_Impl for ShellContractMock_Impl {
    fn TranslateAcceleratorGlobal(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInputObjectSite_Impl for ShellContractMock_Impl {
    fn OnFocusChangeIS(&self, punkobj: windows_core::Ref<'_, windows_core::IUnknown>, fsetfocus: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInputPaneAnimationCoordinator_Impl for ShellContractMock_Impl {
    fn AddAnimation(&self, device: windows_core::Ref<'_, windows_core::IUnknown>, animation: windows_core::Ref<'_, windows::Win32::Graphics::DirectComposition::IDCompositionAnimation>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInputPanelConfiguration_Impl for ShellContractMock_Impl {
    fn EnableFocusTracking(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInputPanelInvocationConfiguration_Impl for ShellContractMock_Impl {
    fn RequireTouchInEditControl(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInsertItem_Impl for ShellContractMock_Impl {
    fn InsertItem(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IItemNameLimits_Impl for ShellContractMock_Impl {
    fn GetValidCharacters(&self, ppwszvalidchars: *mut windows_core::PWSTR, ppwszinvalidchars: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxLength(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IKnownFolder_Impl for ShellContractMock_Impl {
    fn GetId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetCategory(&self) -> windows_core::Result<KF_CATEGORY> {
        self.not_implemented()
    }
    fn GetShellItem(&self, dwflags: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPath(&self, dwflags: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetPath(&self, dwflags: u32, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIDList(&self, dwflags: u32) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn GetFolderType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetRedirectionCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFolderDefinition(&self, pkfd: *mut KNOWNFOLDER_DEFINITION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IKnownFolderManager_Impl for ShellContractMock_Impl {
    fn FolderIdFromCsidl(&self, ncsidl: i32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn FolderIdToCsidl(&self, rfid: *const windows_core::GUID) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetFolderIds(&self, ppkfid: *mut *mut windows_core::GUID, pcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolder(&self, rfid: *const windows_core::GUID) -> windows_core::Result<IKnownFolder> {
        self.not_implemented()
    }
    fn GetFolderByName(&self, pszcanonicalname: &windows_core::PCWSTR) -> windows_core::Result<IKnownFolder> {
        self.not_implemented()
    }
    fn RegisterFolder(&self, rfid: *const windows_core::GUID, pkfd: *const KNOWNFOLDER_DEFINITION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterFolder(&self, rfid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindFolderFromPath(&self, pszpath: &windows_core::PCWSTR, mode: FFFP_MODE) -> windows_core::Result<IKnownFolder> {
        self.not_implemented()
    }
    fn FindFolderFromIDList(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<IKnownFolder> {
        self.not_implemented()
    }
    fn Redirect(&self, rfid: *const windows_core::GUID, hwnd: windows::Win32::Foundation::HWND, flags: u32, psztargetpath: &windows_core::PCWSTR, cfolders: u32, pexclusion: *const windows_core::GUID, ppszerror: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILaunchSourceAppUserModelId_Impl for ShellContractMock_Impl {
    fn GetAppUserModelId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ILaunchSourceViewSizePreference_Impl for ShellContractMock_Impl {
    fn GetSourceViewToPosition(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn GetSourceViewSizePreference(&self) -> windows_core::Result<APPLICATION_VIEW_SIZE_PREFERENCE> {
        self.not_implemented()
    }
}

impl ILaunchTargetMonitor_Impl for ShellContractMock_Impl {
    fn GetMonitor(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HMONITOR> {
        self.not_implemented()
    }
}

impl ILaunchTargetViewSizePreference_Impl for ShellContractMock_Impl {
    fn GetTargetViewSizePreference(&self) -> windows_core::Result<APPLICATION_VIEW_SIZE_PREFERENCE> {
        self.not_implemented()
    }
}

impl ILaunchUIContext_Impl for ShellContractMock_Impl {
    fn SetAssociatedWindow(&self, value: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTabGroupingPreference(&self, value: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILaunchUIContextProvider_Impl for ShellContractMock_Impl {
    fn UpdateContext(&self, context: windows_core::Ref<'_, ILaunchUIContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMenuBand_Impl for ShellContractMock_Impl {
    fn IsMenuMessage(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateMenuMessage(&self, pmsg: *mut windows::Win32::UI::WindowsAndMessaging::MSG, plret: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMenuPopup_Impl for ShellContractMock_Impl {
    fn Popup(&self, ppt: *const windows::Win32::Foundation::POINTL, prcexclude: *const windows::Win32::Foundation::RECTL, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSelect(&self, dwselecttype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSubMenu(&self, pmp: windows_core::Ref<'_, IMenuPopup>, fset: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INameSpaceTreeAccessible_Impl for ShellContractMock_Impl {
    fn OnGetDefaultAccessibilityAction(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn OnDoDefaultAccessibilityAction(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnGetAccessibilityRole(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl INameSpaceTreeControl_Impl for ShellContractMock_Impl {
    fn Initialize(&self, hwndparent: windows::Win32::Foundation::HWND, prc: *const windows::Win32::Foundation::RECT, nsctsflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TreeAdvise(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn TreeUnadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendRoot(&self, psiroot: windows_core::Ref<'_, IShellItem>, grfenumflags: u32, grfrootstyle: u32, pif: windows_core::Ref<'_, IShellItemFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertRoot(&self, iindex: i32, psiroot: windows_core::Ref<'_, IShellItem>, grfenumflags: u32, grfrootstyle: u32, pif: windows_core::Ref<'_, IShellItemFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveRoot(&self, psiroot: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllRoots(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRootItems(&self) -> windows_core::Result<IShellItemArray> {
        self.not_implemented()
    }
    fn SetItemState(&self, psi: windows_core::Ref<'_, IShellItem>, nstcismask: u32, nstcisflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemState(&self, psi: windows_core::Ref<'_, IShellItem>, nstcismask: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSelectedItems(&self) -> windows_core::Result<IShellItemArray> {
        self.not_implemented()
    }
    fn GetItemCustomState(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetItemCustomState(&self, psi: windows_core::Ref<'_, IShellItem>, istatenumber: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnsureItemVisible(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTheme(&self, psztheme: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextItem(&self, psi: windows_core::Ref<'_, IShellItem>, nstcgi: NSTCGNI) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn HitTest(&self, ppt: *const windows::Win32::Foundation::POINT) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn GetItemRect(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn CollapseAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INameSpaceTreeControl2_Impl for ShellContractMock_Impl {
    fn SetControlStyle(&self, nstcsmask: u32, nstcsstyle: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetControlStyle(&self, nstcsmask: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetControlStyle2(&self, nstcsmask: NSTCSTYLE2, nstcsstyle: NSTCSTYLE2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetControlStyle2(&self, nstcsmask: NSTCSTYLE2) -> windows_core::Result<NSTCSTYLE2> {
        self.not_implemented()
    }
}

impl INameSpaceTreeControlCustomDraw_Impl for ShellContractMock_Impl {
    fn PrePaint(&self, hdc: windows::Win32::Graphics::Gdi::HDC, prc: *const windows::Win32::Foundation::RECT) -> windows_core::Result<windows::Win32::Foundation::LRESULT> {
        self.not_implemented()
    }
    fn PostPaint(&self, hdc: windows::Win32::Graphics::Gdi::HDC, prc: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ItemPrePaint(&self, hdc: windows::Win32::Graphics::Gdi::HDC, prc: *const windows::Win32::Foundation::RECT, pnstccditem: *const NSTCCUSTOMDRAW, pclrtext: *mut windows::Win32::Foundation::COLORREF, pclrtextbk: *mut windows::Win32::Foundation::COLORREF, plres: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ItemPostPaint(&self, hdc: windows::Win32::Graphics::Gdi::HDC, prc: *const windows::Win32::Foundation::RECT, pnstccditem: *const NSTCCUSTOMDRAW) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INameSpaceTreeControlDropHandler_Impl for ShellContractMock_Impl {
    fn OnDragEnter(&self, psiover: windows_core::Ref<'_, IShellItem>, psiadata: windows_core::Ref<'_, IShellItemArray>, foutsidesource: windows_core::BOOL, grfkeystate: u32, pdweffect: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDragOver(&self, psiover: windows_core::Ref<'_, IShellItem>, psiadata: windows_core::Ref<'_, IShellItemArray>, grfkeystate: u32, pdweffect: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDragPosition(&self, psiover: windows_core::Ref<'_, IShellItem>, psiadata: windows_core::Ref<'_, IShellItemArray>, inewposition: i32, ioldposition: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDrop(&self, psiover: windows_core::Ref<'_, IShellItem>, psiadata: windows_core::Ref<'_, IShellItemArray>, iposition: i32, grfkeystate: u32, pdweffect: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDropPosition(&self, psiover: windows_core::Ref<'_, IShellItem>, psiadata: windows_core::Ref<'_, IShellItemArray>, inewposition: i32, ioldposition: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDragLeave(&self, psiover: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INameSpaceTreeControlEvents_Impl for ShellContractMock_Impl {
    fn OnItemClick(&self, psi: windows_core::Ref<'_, IShellItem>, nstcehittest: u32, nstceclicktype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPropertyItemCommit(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnItemStateChanging(&self, psi: windows_core::Ref<'_, IShellItem>, nstcismask: u32, nstcisstate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnItemStateChanged(&self, psi: windows_core::Ref<'_, IShellItem>, nstcismask: u32, nstcisstate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSelectionChanged(&self, psiaselection: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnKeyboardInput(&self, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBeforeExpand(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAfterExpand(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBeginLabelEdit(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndLabelEdit(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnGetToolTip(&self, psi: windows_core::Ref<'_, IShellItem>, psztip: windows_core::PWSTR, cchtip: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBeforeItemDelete(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnItemAdded(&self, psi: windows_core::Ref<'_, IShellItem>, fisroot: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnItemDeleted(&self, psi: windows_core::Ref<'_, IShellItem>, fisroot: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBeforeContextMenu(&self, psi: windows_core::Ref<'_, IShellItem>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAfterContextMenu(&self, psi: windows_core::Ref<'_, IShellItem>, pcmin: windows_core::Ref<'_, IContextMenu>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBeforeStateImageChange(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnGetDefaultIconIndex(&self, psi: windows_core::Ref<'_, IShellItem>, pidefaulticon: *mut i32, piopenicon: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INameSpaceTreeControlFolderCapabilities_Impl for ShellContractMock_Impl {
    fn GetFolderCapabilities(&self, nfcmask: NSTCFOLDERCAPABILITIES) -> windows_core::Result<NSTCFOLDERCAPABILITIES> {
        self.not_implemented()
    }
}

impl INamedPropertyBag_Impl for ShellContractMock_Impl {
    fn ReadPropertyNPB(&self, pszbagname: &windows_core::PCWSTR, pszpropname: &windows_core::PCWSTR, pvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePropertyNPB(&self, pszbagname: &windows_core::PCWSTR, pszpropname: &windows_core::PCWSTR, pvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePropertyNPB(&self, pszbagname: &windows_core::PCWSTR, pszpropname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INamespaceWalk_Impl for ShellContractMock_Impl {
    fn Walk(&self, punktowalk: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32, cdepth: i32, pnswcb: windows_core::Ref<'_, INamespaceWalkCB>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIDArrayResult(&self, pcitems: *mut u32, prgpidl: *mut *mut *mut Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INamespaceWalkCB_Impl for ShellContractMock_Impl {
    fn FoundItem(&self, psf: windows_core::Ref<'_, IShellFolder>, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnterFolder(&self, psf: windows_core::Ref<'_, IShellFolder>, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LeaveFolder(&self, psf: windows_core::Ref<'_, IShellFolder>, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeProgressDialog(&self, ppsztitle: *mut windows_core::PWSTR, ppszcancel: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INamespaceWalkCB2_Impl for ShellContractMock_Impl {
    fn WalkComplete(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetworkFolderInternal_Impl for ShellContractMock_Impl {
    fn GetResourceDisplayType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetIDList(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn GetProvider(&self, itemidcount: u32, itemids: *const *const Common::ITEMIDLIST, providermaxlength: u32, provider: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INewMenuClient_Impl for ShellContractMock_Impl {
    fn IncludeItems(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SelectAndEditItem(&self, pidlitem: *const Common::ITEMIDLIST, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INewShortcutHookA_Impl for ShellContractMock_Impl {
    fn SetReferent(&self, pcszreferent: &windows_core::PCSTR, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReferent(&self, pszreferent: windows_core::PSTR, cchreferent: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFolder(&self, pcszfolder: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolder(&self, pszfolder: windows_core::PSTR, cchfolder: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pszname: windows_core::PSTR, cchname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtension(&self, pszextension: windows_core::PSTR, cchextension: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INewShortcutHookW_Impl for ShellContractMock_Impl {
    fn SetReferent(&self, pcszreferent: &windows_core::PCWSTR, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReferent(&self, pszreferent: windows_core::PWSTR, cchreferent: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFolder(&self, pcszfolder: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolder(&self, pszfolder: windows_core::PWSTR, cchfolder: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pszname: windows_core::PWSTR, cchname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtension(&self, pszextension: windows_core::PWSTR, cchextension: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INewWDEvents_Impl for ShellContractMock_Impl {
    fn PassportAuthenticate(&self, bstrsigninurl: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IWebWizardHost_Impl for ShellContractMock_Impl {
    fn FinalBack(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinalNext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCaption(&self, bstrcaption: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Caption(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_Property(&self, bstrpropertyname: &windows_core::BSTR, pvproperty: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Property(&self, bstrpropertyname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetWizardButtons(&self, vfenableback: windows::Win32::Foundation::VARIANT_BOOL, vfenablenext: windows::Win32::Foundation::VARIANT_BOOL, vflastpage: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHeaderText(&self, bstrheadertitle: &windows_core::BSTR, bstrheadersubtitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INewWindowManager_Impl for ShellContractMock_Impl {
    fn EvaluateNewWindow(&self, pszurl: &windows_core::PCWSTR, pszname: &windows_core::PCWSTR, pszurlcontext: &windows_core::PCWSTR, pszfeatures: &windows_core::PCWSTR, freplace: windows_core::BOOL, dwflags: u32, dwuseractiontime: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INotifyReplica_Impl for ShellContractMock_Impl {
    fn YouAreAReplica(&self, ulcotherreplicas: u32, rgpmkotherreplicas: *mut Option<windows::Win32::System::Com::IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjMgr_Impl for ShellContractMock_Impl {
    fn Append(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectProvider_Impl for ShellContractMock_Impl {
    fn QueryObject(&self, guidobject: *const windows_core::GUID, riid: *const windows_core::GUID, ppvout: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectWithAppUserModelID_Impl for ShellContractMock_Impl {
    fn SetAppID(&self, pszappid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAppID(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IObjectWithBackReferences_Impl for ShellContractMock_Impl {
    fn RemoveBackReferences(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectWithCancelEvent_Impl for ShellContractMock_Impl {
    fn GetCancelEvent(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl IObjectWithFolderEnumMode_Impl for ShellContractMock_Impl {
    fn SetMode(&self, femode: FOLDER_ENUM_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMode(&self) -> windows_core::Result<FOLDER_ENUM_MODE> {
        self.not_implemented()
    }
}

impl IObjectWithProgID_Impl for ShellContractMock_Impl {
    fn SetProgID(&self, pszprogid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgID(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IObjectWithSelection_Impl for ShellContractMock_Impl {
    fn SetSelection(&self, psia: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelection(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpenControlPanel_Impl for ShellContractMock_Impl {
    fn Open(&self, pszname: &windows_core::PCWSTR, pszpage: &windows_core::PCWSTR, punksite: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPath(&self, pszname: &windows_core::PCWSTR, pszpath: windows_core::PWSTR, cchpath: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentView(&self) -> windows_core::Result<CPVIEW> {
        self.not_implemented()
    }
}

impl IOpenSearchSource_Impl for ShellContractMock_Impl {
    fn GetResults(&self, hwnd: windows::Win32::Foundation::HWND, pszquery: &windows_core::PCWSTR, dwstartindex: u32, dwcount: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOperationsProgressDialog_Impl for ShellContractMock_Impl {
    fn StartProgressDialog(&self, hwndowner: windows::Win32::Foundation::HWND, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopProgressDialog(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOperation(&self, action: SPACTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMode(&self, mode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateProgress(&self, ullpointscurrent: u64, ullpointstotal: u64, ullsizecurrent: u64, ullsizetotal: u64, ullitemscurrent: u64, ullitemstotal: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateLocations(&self, psisource: windows_core::Ref<'_, IShellItem>, psitarget: windows_core::Ref<'_, IShellItem>, psiitem: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetTimer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseTimer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumeTimer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMilliseconds(&self, pullelapsed: *mut u64, pullremaining: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOperationStatus(&self) -> windows_core::Result<PropertiesSystem::PDOPSTATUS> {
        self.not_implemented()
    }
}

impl IPackageDebugSettings_Impl for ShellContractMock_Impl {
    fn EnableDebugging(&self, packagefullname: &windows_core::PCWSTR, debuggercommandline: &windows_core::PCWSTR, environment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableDebugging(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Suspend(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateAllProcesses(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTargetSessionId(&self, sessionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateBackgroundTasks(&self, packagefullname: &windows_core::PCWSTR, taskcount: *mut u32, taskids: *mut *mut windows_core::GUID, tasknames: *mut *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateBackgroundTask(&self, taskid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServicing(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopServicing(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartSessionRedirection(&self, packagefullname: &windows_core::PCWSTR, sessionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopSessionRedirection(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPackageExecutionState(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<PACKAGE_EXECUTION_STATE> {
        self.not_implemented()
    }
    fn RegisterForPackageStateChanges(&self, packagefullname: &windows_core::PCWSTR, ppackageexecutionstatechangenotification: windows_core::Ref<'_, IPackageExecutionStateChangeNotification>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UnregisterForPackageStateChanges(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPackageDebugSettings2_Impl for ShellContractMock_Impl {
    fn EnumerateApps(&self, packagefullname: &windows_core::PCWSTR, appcount: *mut u32, appusermodelids: *mut *mut windows_core::PWSTR, appdisplaynames: *mut *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPackageExecutionStateChangeNotification_Impl for ShellContractMock_Impl {
    fn OnStateChanged(&self, pszpackagefullname: &windows_core::PCWSTR, pesnewstate: PACKAGE_EXECUTION_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IParentAndItem_Impl for ShellContractMock_Impl {
    fn SetParentAndItem(&self, pidlparent: *const Common::ITEMIDLIST, psf: windows_core::Ref<'_, IShellFolder>, pidlchild: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParentAndItem(&self, ppidlparent: *mut *mut Common::ITEMIDLIST, ppsf: windows_core::OutRef<'_, IShellFolder>, ppidlchild: *mut *mut Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IParseAndCreateItem_Impl for ShellContractMock_Impl {
    fn SetItem(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItem(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersistFolder_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersist_Impl for ShellContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IPersistFolder2_Impl for ShellContractMock_Impl {
    fn GetCurFolder(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
}

impl IPersistFolder3_Impl for ShellContractMock_Impl {
    fn InitializeEx(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pidlroot: *const Common::ITEMIDLIST, ppfti: *const PERSIST_FOLDER_TARGET_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolderTargetInfo(&self, ppfti: *mut PERSIST_FOLDER_TARGET_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersistIDList_Impl for ShellContractMock_Impl {
    fn SetIDList(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIDList(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
}

impl IPreviewHandler_Impl for ShellContractMock_Impl {
    fn SetWindow(&self, hwnd: windows::Win32::Foundation::HWND, prc: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRect(&self, prc: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoPreview(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryFocus(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn TranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPreviewHandlerFrame_Impl for ShellContractMock_Impl {
    fn GetWindowContext(&self) -> windows_core::Result<PREVIEWHANDLERFRAMEINFO> {
        self.not_implemented()
    }
    fn TranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPreviewHandlerVisuals_Impl for ShellContractMock_Impl {
    fn SetBackgroundColor(&self, color: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFont(&self, plf: *const windows::Win32::Graphics::Gdi::LOGFONTW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextColor(&self, color: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPreviousVersionsInfo_Impl for ShellContractMock_Impl {
    fn AreSnapshotsAvailable(&self, pszpath: &windows_core::PCWSTR, foktobeslow: windows_core::BOOL) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IProfferService_Impl for ShellContractMock_Impl {
    fn ProfferService(&self, serviceid: *const windows_core::GUID, serviceprovider: windows_core::Ref<'_, windows::Win32::System::Com::IServiceProvider>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RevokeService(&self, cookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProgressDialog_Impl for ShellContractMock_Impl {
    fn StartProgressDialog(&self, hwndparent: windows::Win32::Foundation::HWND, punkenablemodless: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32, pvresevered: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopProgressDialog(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTitle(&self, pwztitle: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAnimation(&self, hinstanimation: windows::Win32::Foundation::HINSTANCE, idanimation: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasUserCancelled(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetProgress(&self, dwcompleted: u32, dwtotal: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProgress64(&self, ullcompleted: u64, ulltotal: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLine(&self, dwlinenum: u32, pwzstring: &windows_core::PCWSTR, fcompactpath: windows_core::BOOL, pvresevered: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCancelMsg(&self, pwzcancelmsg: &windows_core::PCWSTR, pvresevered: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Timer(&self, dwtimeraction: u32, pvresevered: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPropertyKeyStore_Impl for ShellContractMock_Impl {
    fn GetKeyCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetKeyAt(&self, index: i32, pkey: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendKey(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteKey(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKeyInStore(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveKey(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPublishedApp_Impl for ShellContractMock_Impl {
    fn Install(&self, pstinstall: *const windows::Win32::Foundation::SYSTEMTIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPublishedAppInfo(&self, ppai: *mut PUBAPPINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unschedule(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellApp_Impl for ShellContractMock_Impl {
    fn GetAppInfo(&self, pai: *mut APPINFODATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPossibleActions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSlowAppInfo(&self, psaid: *mut SLOWAPPINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCachedSlowAppInfo(&self, psaid: *mut SLOWAPPINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsInstalled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPublishedApp2_Impl for ShellContractMock_Impl {
    fn Install2(&self, pstinstall: *const windows::Win32::Foundation::SYSTEMTIME, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPublishingWizard_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pdo: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, dwoptions: u32, pszservicescope: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransferManifest(&self, phrfromtransfer: *mut windows_core::HRESULT, pdocmanifest: windows_core::OutRef<'_, windows::Win32::Data::Xml::MsXml::IXMLDOMDocument>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWizardExtension_Impl for ShellContractMock_Impl {
    fn AddPages(&self, apages: *mut windows::Win32::UI::Controls::HPROPSHEETPAGE, cpages: u32, pnpagesadded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFirstPage(&self) -> windows_core::Result<windows::Win32::UI::Controls::HPROPSHEETPAGE> {
        self.not_implemented()
    }
    fn GetLastPage(&self) -> windows_core::Result<windows::Win32::UI::Controls::HPROPSHEETPAGE> {
        self.not_implemented()
    }
}

impl IQueryAssociations_Impl for ShellContractMock_Impl {
    fn Init(&self, flags: ASSOCF, pszassoc: &windows_core::PCWSTR, hkprogid: windows::Win32::System::Registry::HKEY, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetString(&self, flags: ASSOCF, str: ASSOCSTR, pszextra: &windows_core::PCWSTR, pszout: windows_core::PWSTR, pcchout: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKey(&self, flags: ASSOCF, key: ASSOCKEY, pszextra: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Registry::HKEY> {
        self.not_implemented()
    }
    fn GetData(&self, flags: ASSOCF, data: ASSOCDATA, pszextra: &windows_core::PCWSTR, pvout: *mut core::ffi::c_void, pcbout: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnum(&self, flags: ASSOCF, assocenum: ASSOCENUM, pszextra: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppvout: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueryCancelAutoPlay_Impl for ShellContractMock_Impl {
    fn AllowAutoPlay(&self, pszpath: &windows_core::PCWSTR, dwcontenttype: u32, pszlabel: &windows_core::PCWSTR, dwserialnumber: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueryCodePage_Impl for ShellContractMock_Impl {
    fn GetCodePage(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodePage(&self, uicodepage: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueryContinue_Impl for ShellContractMock_Impl {
    fn QueryContinue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueryContinueWithStatus_Impl for ShellContractMock_Impl {
    fn SetStatusMessage(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueryInfo_Impl for ShellContractMock_Impl {
    fn GetInfoTip(&self, dwflags: &QITIPF_FLAGS) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetInfoFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IRegTreeItem_Impl for ShellContractMock_Impl {
    fn GetCheckState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetCheckState(&self, bcheck: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRelatedItem_Impl for ShellContractMock_Impl {
    fn GetItemIDList(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn GetItem(&self) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
}

impl IRemoteComputer_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pszmachine: &windows_core::PCWSTR, benumerating: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResolveShellLink_Impl for ShellContractMock_Impl {
    fn ResolveShellLink(&self, punklink: windows_core::Ref<'_, windows_core::IUnknown>, hwnd: windows::Win32::Foundation::HWND, fflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResultsFolder_Impl for ShellContractMock_Impl {
    fn AddItem(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddIDList(&self, pidl: *const Common::ITEMIDLIST, ppidladded: *mut *mut Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveIDList(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRunnableTask_Impl for ShellContractMock_Impl {
    fn Run(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Kill(&self, bwait: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Suspend(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRunning(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IScriptErrorList_Impl for ShellContractMock_Impl {
    fn advanceError(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn retreatError(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn canAdvanceError(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn canRetreatError(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn getErrorLine(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getErrorChar(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getErrorCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getErrorMsg(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getErrorUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getAlwaysShowLockState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn getDetailsPaneOpen(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn setDetailsPaneOpen(&self, fdetailspaneopen: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getPerErrorDisplay(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn setPerErrorDisplay(&self, fpererrordisplay: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchBoxInfo_Impl for ShellContractMock_Impl {
    fn GetCondition(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISearchContext_Impl for ShellContractMock_Impl {
    fn GetSearchUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSearchText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSearchStyle(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISearchFolderItemFactory_Impl for ShellContractMock_Impl {
    fn SetDisplayName(&self, pszdisplayname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFolderTypeID(&self, ftid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFolderLogicalViewMode(&self, flvm: FOLDERLOGICALVIEWMODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIconSize(&self, iiconsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVisibleColumns(&self, cvisiblecolumns: u32, rgkey: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSortColumns(&self, csortcolumns: u32, rgsortcolumns: *const SORTCOLUMN) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGroupColumn(&self, keygroup: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStacks(&self, cstackkeys: u32, rgstackkeys: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScope(&self, psiascope: windows_core::Ref<'_, IShellItemArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCondition(&self, pcondition: windows_core::Ref<'_, windows::Win32::System::Search::ICondition>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShellItem(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIDList(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
}

impl ISharedBitmap_Impl for ShellContractMock_Impl {
    fn GetSharedBitmap(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP> {
        self.not_implemented()
    }
    fn GetSize(&self) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
    fn GetFormat(&self) -> windows_core::Result<WTS_ALPHATYPE> {
        self.not_implemented()
    }
    fn InitializeBitmap(&self, hbm: windows::Win32::Graphics::Gdi::HBITMAP, wtsat: WTS_ALPHATYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Detach(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP> {
        self.not_implemented()
    }
}

impl ISharingConfigurationManager_Impl for ShellContractMock_Impl {
    fn CreateShare(&self, dsid: DEF_SHARE_ID, role: SHARE_ROLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteShare(&self, dsid: DEF_SHARE_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShareExists(&self, dsid: DEF_SHARE_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSharePermissions(&self, dsid: DEF_SHARE_ID) -> windows_core::Result<SHARE_ROLE> {
        self.not_implemented()
    }
    fn SharePrinters(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopSharingPrinters(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ArePrintersShared(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellBrowser_Impl for ShellContractMock_Impl {
    fn InsertMenusSB(&self, hmenushared: windows::Win32::UI::WindowsAndMessaging::HMENU, lpmenuwidths: *mut windows::Win32::System::Ole::OLEMENUGROUPWIDTHS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMenuSB(&self, hmenushared: windows::Win32::UI::WindowsAndMessaging::HMENU, holemenures: isize, hwndactiveobject: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveMenusSB(&self, hmenushared: windows::Win32::UI::WindowsAndMessaging::HMENU) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatusTextSB(&self, pszstatustext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableModelessSB(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateAcceleratorSB(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG, wid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BrowseObject(&self, pidl: *const Common::ITEMIDLIST, wflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewStateStream(&self, grfmode: u32) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn GetControlWindow(&self, id: u32) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn SendControlMsg(&self, id: u32, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM, pret: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryActiveShellView(&self) -> windows_core::Result<IShellView> {
        self.not_implemented()
    }
    fn OnViewWindowActive(&self, pshv: windows_core::Ref<'_, IShellView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetToolbarItems(&self, lpbuttons: *const windows::Win32::UI::Controls::TBBUTTON, nbuttons: u32, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellChangeNotify_Impl for ShellContractMock_Impl {
    fn OnChange(&self, levent: i32, pidl1: *const Common::ITEMIDLIST, pidl2: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellDetails_Impl for ShellContractMock_Impl {
    fn GetDetailsOf(&self, pidl: *const Common::ITEMIDLIST, icolumn: u32, pdetails: *mut Common::SHELLDETAILS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ColumnClick(&self, icolumn: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellDispatch_Impl for ShellContractMock_Impl {
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn NameSpace(&self, vdir: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<Folder> {
        self.not_implemented()
    }
    fn BrowseForFolder(&self, hwnd: i32, title: &windows_core::BSTR, options: i32, rootfolder: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<Folder> {
        self.not_implemented()
    }
    fn Windows(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Open(&self, vdir: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Explore(&self, vdir: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinimizeAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UndoMinimizeALL(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileRun(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CascadeWindows(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TileVertically(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TileHorizontally(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutdownWindows(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Suspend(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EjectPC(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTime(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TrayProperties(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Help(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindFiles(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindComputer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshMenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlPanelItem(&self, bstrdir: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellDispatch2_Impl for ShellContractMock_Impl {
    fn IsRestricted(&self, group: &windows_core::BSTR, restriction: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ShellExecute(&self, file: &windows_core::BSTR, vargs: &windows::Win32::System::Variant::VARIANT, vdir: &windows::Win32::System::Variant::VARIANT, voperation: &windows::Win32::System::Variant::VARIANT, vshow: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindPrinter(&self, name: &windows_core::BSTR, location: &windows_core::BSTR, model: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemInformation(&self, name: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ServiceStart(&self, servicename: &windows_core::BSTR, persistent: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ServiceStop(&self, servicename: &windows_core::BSTR, persistent: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsServiceRunning(&self, servicename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CanStartStopService(&self, servicename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ShowBrowserBar(&self, bstrclsid: &windows_core::BSTR, bshow: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IShellDispatch3_Impl for ShellContractMock_Impl {
    fn AddToRecent(&self, varfile: &windows::Win32::System::Variant::VARIANT, bstrcategory: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellDispatch4_Impl for ShellContractMock_Impl {
    fn WindowsSecurity(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ToggleDesktop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExplorerPolicy(&self, bstrpolicyname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetSetting(&self, lsetting: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IShellDispatch5_Impl for ShellContractMock_Impl {
    fn WindowSwitcher(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellDispatch6_Impl for ShellContractMock_Impl {
    fn SearchCommand(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellExtInit_Impl for ShellContractMock_Impl {
    fn Initialize(&self, pidlfolder: *const Common::ITEMIDLIST, pdtobj: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, hkeyprogid: windows::Win32::System::Registry::HKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFavoritesNameSpace_Impl for ShellContractMock_Impl {
    fn MoveSelectionUp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveSelectionDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetSort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NewFolder(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Synchronize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Import(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Export(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeContextMenuCommand(&self, strcommand: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveSelectionTo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubscriptionsEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CreateSubscriptionForSelection(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DeleteSubscriptionForSelection(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetRoot(&self, bstrfullpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFolder_Impl for ShellContractMock_Impl {
    fn ParseDisplayName(&self, hwnd: windows::Win32::Foundation::HWND, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pszdisplayname: &windows_core::PCWSTR, pcheaten: *const u32, ppidl: *mut *mut Common::ITEMIDLIST, pdwattributes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumObjects(&self, hwnd: windows::Win32::Foundation::HWND, grfflags: u32, ppenumidlist: windows_core::OutRef<'_, IEnumIDList>) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn BindToObject(&self, pidl: *const Common::ITEMIDLIST, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindToStorage(&self, pidl: *const Common::ITEMIDLIST, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompareIDs(&self, lparam: windows::Win32::Foundation::LPARAM, pidl1: *const Common::ITEMIDLIST, pidl2: *const Common::ITEMIDLIST) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn CreateViewObject(&self, hwndowner: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributesOf(&self, cidl: u32, apidl: *const *const Common::ITEMIDLIST, rgfinout: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUIObjectOf(&self, hwndowner: windows::Win32::Foundation::HWND, cidl: u32, apidl: *const *const Common::ITEMIDLIST, riid: *const windows_core::GUID, rgfreserved: *const u32, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayNameOf(&self, pidl: *const Common::ITEMIDLIST, uflags: SHGDNF, pname: *mut Common::STRRET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNameOf(&self, hwnd: windows::Win32::Foundation::HWND, pidl: *const Common::ITEMIDLIST, pszname: &windows_core::PCWSTR, uflags: SHGDNF, ppidlout: *mut *mut Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFolder2_Impl for ShellContractMock_Impl {
    fn GetDefaultSearchGUID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn EnumSearches(&self) -> windows_core::Result<IEnumExtraSearch> {
        self.not_implemented()
    }
    fn GetDefaultColumn(&self, dwres: u32, psort: *mut u32, pdisplay: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultColumnState(&self, icolumn: u32) -> windows_core::Result<Common::SHCOLSTATE> {
        self.not_implemented()
    }
    fn GetDetailsEx(&self, pidl: *const Common::ITEMIDLIST, pscid: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetDetailsOf(&self, pidl: *const Common::ITEMIDLIST, icolumn: u32, psd: *mut Common::SHELLDETAILS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MapColumnToSCID(&self, icolumn: u32, pscid: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFolderBand_Impl for ShellContractMock_Impl {
    fn InitializeSFB(&self, psf: windows_core::Ref<'_, IShellFolder>, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBandInfoSFB(&self, pbi: *const BANDINFOSFB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBandInfoSFB(&self, pbi: *mut BANDINFOSFB) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFolderView_Impl for ShellContractMock_Impl {
    fn Rearrange(&self, lparamsort: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetArrangeParam(&self) -> windows_core::Result<windows::Win32::Foundation::LPARAM> {
        self.not_implemented()
    }
    fn ArrangeGrid(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoArrange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAutoArrange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddObject(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetObject(&self, ppidl: *mut *mut Common::ITEMIDLIST, uitem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveObject(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetObjectCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetObjectCount(&self, ucount: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateObject(&self, pidlold: *const Common::ITEMIDLIST, pidlnew: *const Common::ITEMIDLIST) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RefreshObject(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRedraw(&self, bredraw: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelectedCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSelectedObjects(&self, pppidl: *mut *mut *mut Common::ITEMIDLIST, puitems: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDropOnSource(&self, pdroptarget: windows_core::Ref<'_, windows::Win32::System::Ole::IDropTarget>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDragPoint(&self) -> windows_core::Result<windows::Win32::Foundation::POINT> {
        self.not_implemented()
    }
    fn GetDropPoint(&self) -> windows_core::Result<windows::Win32::Foundation::POINT> {
        self.not_implemented()
    }
    fn MoveIcons(&self, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetItemPos(&self, pidl: *const Common::ITEMIDLIST, ppt: *const windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsBkDropTarget(&self, pdroptarget: windows_core::Ref<'_, windows::Win32::System::Ole::IDropTarget>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClipboard(&self, bmove: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPoints(&self, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemSpacing(&self) -> windows_core::Result<ITEMSPACING> {
        self.not_implemented()
    }
    fn SetCallback(&self, pnewcb: windows_core::Ref<'_, IShellFolderViewCB>) -> windows_core::Result<IShellFolderViewCB> {
        self.not_implemented()
    }
    fn Select(&self, dwflags: &SFVS_SELECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySupport(&self, pdwsupport: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAutomationObject(&self, pdisp: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFolderViewCB_Impl for ShellContractMock_Impl {
    fn MessageSFVCB(&self, umsg: &SFVM_MESSAGE_ID, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFolderViewDual_Impl for ShellContractMock_Impl {
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Folder(&self) -> windows_core::Result<Folder> {
        self.not_implemented()
    }
    fn SelectedItems(&self) -> windows_core::Result<FolderItems> {
        self.not_implemented()
    }
    fn FocusedItem(&self) -> windows_core::Result<FolderItem> {
        self.not_implemented()
    }
    fn SelectItem(&self, pvfi: *const windows::Win32::System::Variant::VARIANT, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PopupItemMenu(&self, pfi: windows_core::Ref<'_, FolderItem>, vx: &windows::Win32::System::Variant::VARIANT, vy: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Script(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn ViewOptions(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IShellFolderViewDual2_Impl for ShellContractMock_Impl {
    fn CurrentViewMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentViewMode(&self, viewmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectItemRelative(&self, irelative: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellFolderViewDual3_Impl for ShellContractMock_Impl {
    fn GroupBy(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetGroupBy(&self, bstrgroupby: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFolderFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SortColumns(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSortColumns(&self, bstrsortcolumns: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIconSize(&self, iiconsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IconSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FilterView(&self, bstrfiltertext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellIcon_Impl for ShellContractMock_Impl {
    fn GetIconOf(&self, pidl: *const Common::ITEMIDLIST, flags: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IShellIconOverlay_Impl for ShellContractMock_Impl {
    fn GetOverlayIndex(&self, pidl: *const Common::ITEMIDLIST, pindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOverlayIconIndex(&self, pidl: *const Common::ITEMIDLIST, piconindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellIconOverlayIdentifier_Impl for ShellContractMock_Impl {
    fn IsMemberOf(&self, pwszpath: &windows_core::PCWSTR, dwattrib: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOverlayInfo(&self, pwsziconfile: windows_core::PWSTR, cchmax: i32, pindex: *mut i32, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IShellIconOverlayManager_Impl for ShellContractMock_Impl {
    fn GetFileOverlayInfo(&self, pwszpath: &windows_core::PCWSTR, dwattrib: u32, pindex: *mut i32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReservedOverlayInfo(&self, pwszpath: &windows_core::PCWSTR, dwattrib: u32, pindex: *mut i32, dwflags: u32, ireservedid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshOverlayImages(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadNonloadedOverlayIdentifiers(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OverlayIndexFromImageIndex(&self, iimage: i32, piindex: *mut i32, fadd: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellImageData_Impl for ShellContractMock_Impl {
    fn Decode(&self, dwflags: u32, cxdesired: u32, cydesired: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Draw(&self, hdc: windows::Win32::Graphics::Gdi::HDC, prcdest: *mut windows::Win32::Foundation::RECT, prcsrc: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextFrame(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextPage(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrevPage(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransparent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAnimated(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsVector(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsMultipage(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEditable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPrintable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDecoded(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPage(&self, pnpage: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageCount(&self, pcpages: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectPage(&self, ipage: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSize(&self, psize: *mut windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRawDataFormat(&self, pdataformat: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPixelFormat(&self, pformat: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDelay(&self, pdwdelay: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperties(&self, dwmode: u32) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IPropertySetStorage> {
        self.not_implemented()
    }
    fn Rotate(&self, dwangle: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Scale(&self, cx: u32, cy: u32, hints: windows::Win32::Graphics::GdiPlus::InterpolationMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscardEdit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEncoderParams(&self, pbagenc: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IPropertyBag>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayName(&self, wszname: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResolution(&self, puresolutionx: *mut u32, puresolutiony: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEncoderParams(&self, pguidfmt: *mut windows_core::GUID, ppencparams: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterAbort(&self, pabort: windows_core::Ref<'_, IShellImageDataAbort>) -> windows_core::Result<IShellImageDataAbort> {
        self.not_implemented()
    }
    fn CloneFrame(&self, ppimg: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplaceFrame(&self, pimg: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellImageDataAbort_Impl for ShellContractMock_Impl {
    fn QueryAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellImageDataFactory_Impl for ShellContractMock_Impl {
    fn CreateIShellImageData(&self) -> windows_core::Result<IShellImageData> {
        self.not_implemented()
    }
    fn CreateImageFromFile(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<IShellImageData> {
        self.not_implemented()
    }
    fn CreateImageFromStream(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IShellImageData> {
        self.not_implemented()
    }
    fn GetDataFormatFromPath(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IShellItem_Impl for ShellContractMock_Impl {
    fn BindToHandler(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, bhid: *const windows_core::GUID, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParent(&self) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn GetDisplayName(&self, sigdnname: SIGDN) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetAttributes(&self, sfgaomask: windows::Win32::System::SystemServices::SFGAO_FLAGS) -> windows_core::Result<windows::Win32::System::SystemServices::SFGAO_FLAGS> {
        self.not_implemented()
    }
    fn Compare(&self, psi: windows_core::Ref<'_, IShellItem>, hint: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IShellItem2_Impl for ShellContractMock_Impl {
    fn GetPropertyStore(&self, flags: PropertiesSystem::GETPROPERTYSTOREFLAGS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyStoreWithCreateObject(&self, flags: PropertiesSystem::GETPROPERTYSTOREFLAGS, punkcreateobject: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyStoreForKeys(&self, rgkeys: *const windows::Win32::Foundation::PROPERTYKEY, ckeys: u32, flags: PropertiesSystem::GETPROPERTYSTOREFLAGS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyDescriptionList(&self, keytype: *const windows::Win32::Foundation::PROPERTYKEY, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetCLSID(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetFileTime(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn GetInt32(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetString(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetUInt32(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetUInt64(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetBool(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IShellItemArray_Impl for ShellContractMock_Impl {
    fn BindToHandler(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, bhid: *const windows_core::GUID, riid: *const windows_core::GUID, ppvout: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyStore(&self, flags: PropertiesSystem::GETPROPERTYSTOREFLAGS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyDescriptionList(&self, keytype: *const windows::Win32::Foundation::PROPERTYKEY, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributes(&self, attribflags: SIATTRIBFLAGS, sfgaomask: windows::Win32::System::SystemServices::SFGAO_FLAGS) -> windows_core::Result<windows::Win32::System::SystemServices::SFGAO_FLAGS> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItemAt(&self, dwindex: u32) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn EnumItems(&self) -> windows_core::Result<IEnumShellItems> {
        self.not_implemented()
    }
}

impl IShellItemFilter_Impl for ShellContractMock_Impl {
    fn IncludeItem(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumFlagsForItem(&self, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IShellItemImageFactory_Impl for ShellContractMock_Impl {
    fn GetImage(&self, size: &windows::Win32::Foundation::SIZE, flags: SIIGBF) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP> {
        self.not_implemented()
    }
}

impl IShellItemResources_Impl for ShellContractMock_Impl {
    fn GetAttributes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSize(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTimes(&self, pftcreation: *mut windows::Win32::Foundation::FILETIME, pftwrite: *mut windows::Win32::Foundation::FILETIME, pftaccess: *mut windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimes(&self, pftcreation: *const windows::Win32::Foundation::FILETIME, pftwrite: *const windows::Win32::Foundation::FILETIME, pftaccess: *const windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResourceDescription(&self, pcsir: *const SHELL_ITEM_RESOURCE) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn EnumResources(&self) -> windows_core::Result<IEnumResources> {
        self.not_implemented()
    }
    fn SupportsResource(&self, pcsir: *const SHELL_ITEM_RESOURCE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenResource(&self, pcsir: *const SHELL_ITEM_RESOURCE, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateResource(&self, pcsir: *const SHELL_ITEM_RESOURCE, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MarkForDelete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellLibrary_Impl for ShellContractMock_Impl {
    fn LoadLibraryFromItem(&self, psilibrary: windows_core::Ref<'_, IShellItem>, grfmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadLibraryFromKnownFolder(&self, kfidlibrary: *const windows_core::GUID, grfmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFolder(&self, psilocation: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFolder(&self, psilocation: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolders(&self, lff: LIBRARYFOLDERFILTER, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResolveFolder(&self, psifoldertoresolve: windows_core::Ref<'_, IShellItem>, dwtimeout: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultSaveFolder(&self, dsft: DEFAULTSAVEFOLDERTYPE, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultSaveFolder(&self, dsft: DEFAULTSAVEFOLDERTYPE, psi: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self) -> windows_core::Result<LIBRARYOPTIONFLAGS> {
        self.not_implemented()
    }
    fn SetOptions(&self, lofmask: LIBRARYOPTIONFLAGS, lofoptions: LIBRARYOPTIONFLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFolderType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetFolderType(&self, ftid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIcon(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetIcon(&self, pszicon: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, psifoldertosavein: windows_core::Ref<'_, IShellItem>, pszlibraryname: &windows_core::PCWSTR, lsf: LIBRARYSAVEFLAGS) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn SaveInKnownFolder(&self, kfidtosavein: *const windows_core::GUID, pszlibraryname: &windows_core::PCWSTR, lsf: LIBRARYSAVEFLAGS) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
}

impl IShellLinkA_Impl for ShellContractMock_Impl {
    fn GetPath(&self, pszfile: windows_core::PSTR, cch: i32, pfd: *mut windows::Win32::Storage::FileSystem::WIN32_FIND_DATAA, fflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIDList(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn SetIDList(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self, pszname: windows_core::PSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, pszname: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWorkingDirectory(&self, pszdir: windows_core::PSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWorkingDirectory(&self, pszdir: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetArguments(&self, pszargs: windows_core::PSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetArguments(&self, pszargs: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHotkey(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SetHotkey(&self, whotkey: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShowCmd(&self) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD> {
        self.not_implemented()
    }
    fn SetShowCmd(&self, ishowcmd: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconLocation(&self, psziconpath: windows_core::PSTR, cch: i32, piicon: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIconLocation(&self, psziconpath: &windows_core::PCSTR, iicon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRelativePath(&self, pszpathrel: &windows_core::PCSTR, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resolve(&self, hwnd: windows::Win32::Foundation::HWND, fflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPath(&self, pszfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellLinkDataList_Impl for ShellContractMock_Impl {
    fn AddDataBlock(&self, pdatablock: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyDataBlock(&self, dwsig: u32, ppdatablock: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveDataBlock(&self, dwsig: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellLinkDual_Impl for ShellContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPath(&self, bs: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bs: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WorkingDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetWorkingDirectory(&self, bs: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Arguments(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetArguments(&self, bs: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hotkey(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHotkey(&self, ihk: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowCommand(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetShowCommand(&self, ishowcommand: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resolve(&self, fflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconLocation(&self, pbs: *mut windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetIconLocation(&self, bs: &windows_core::BSTR, iicon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, vwhere: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellLinkDual2_Impl for ShellContractMock_Impl {
    fn Target(&self) -> windows_core::Result<FolderItem> {
        self.not_implemented()
    }
}

impl IShellLinkW_Impl for ShellContractMock_Impl {
    fn GetPath(&self, pszfile: windows_core::PWSTR, cch: i32, pfd: *mut windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW, fflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIDList(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
    fn SetIDList(&self, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self, pszname: windows_core::PWSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWorkingDirectory(&self, pszdir: windows_core::PWSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWorkingDirectory(&self, pszdir: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetArguments(&self, pszargs: windows_core::PWSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetArguments(&self, pszargs: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHotkey(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SetHotkey(&self, whotkey: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShowCmd(&self) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD> {
        self.not_implemented()
    }
    fn SetShowCmd(&self, ishowcmd: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconLocation(&self, psziconpath: windows_core::PWSTR, cch: i32, piicon: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIconLocation(&self, psziconpath: &windows_core::PCWSTR, iicon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRelativePath(&self, pszpathrel: &windows_core::PCWSTR, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resolve(&self, hwnd: windows::Win32::Foundation::HWND, fflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPath(&self, pszfile: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellMenu_Impl for ShellContractMock_Impl {
    fn Initialize(&self, psmc: windows_core::Ref<'_, IShellMenuCallback>, uid: u32, uidancestor: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMenuInfo(&self, ppsmc: windows_core::OutRef<'_, IShellMenuCallback>, puid: *mut u32, puidancestor: *mut u32, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetShellFolder(&self, psf: windows_core::Ref<'_, IShellFolder>, pidlfolder: *const Common::ITEMIDLIST, hkey: windows::Win32::System::Registry::HKEY, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShellFolder(&self, pdwflags: *mut u32, ppidl: *mut *mut Common::ITEMIDLIST, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMenu(&self, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, hwnd: windows::Win32::Foundation::HWND, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMenu(&self, phmenu: *mut windows::Win32::UI::WindowsAndMessaging::HMENU, phwnd: *mut windows::Win32::Foundation::HWND, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvalidateItem(&self, psmd: *const SMDATA, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self, psmd: *mut SMDATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMenuToolbar(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellMenuCallback_Impl for ShellContractMock_Impl {
    fn CallbackSM(&self, psmd: *mut SMDATA, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellNameSpace_Impl for ShellContractMock_Impl {
    fn EnumOptions(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEnumOptions(&self, lval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectedItem(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SetSelectedItem(&self, pitem: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Root(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetRoot(&self, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Depth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDepth(&self, idepth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Mode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMode(&self, umode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTVFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TVFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Columns(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetColumns(&self, bstrcolumns: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CountViewTypes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetViewType(&self, itype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectedItems(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Expand(&self, var: &windows::Win32::System::Variant::VARIANT, idepth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnselectAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellPropSheetExt_Impl for ShellContractMock_Impl {
    fn AddPages(&self, pfnaddpage: windows::Win32::UI::Controls::LPFNSVADDPROPSHEETPAGE, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplacePage(&self, upageid: u32, pfnreplacewith: windows::Win32::UI::Controls::LPFNSVADDPROPSHEETPAGE, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellRunDll_Impl for ShellContractMock_Impl {
    fn Run(&self, pszargs: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellService_Impl for ShellContractMock_Impl {
    fn SetOwner(&self, punkowner: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellTaskScheduler_Impl for ShellContractMock_Impl {
    fn AddTask(&self, prt: windows_core::Ref<'_, IRunnableTask>, rtoid: *const windows_core::GUID, lparam: usize, dwpriority: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTasks(&self, rtoid: *const windows_core::GUID, lparam: usize, bwaitifrunning: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CountTasks(&self, rtoid: *const windows_core::GUID) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Status(&self, dwreleasestatus: u32, dwthreadtimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellUIHelper_Impl for ShellContractMock_Impl {
    fn ResetFirstBootMode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetSafeMode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshOfflineDesktop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFavorite(&self, url: &windows_core::BSTR, title: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddChannel(&self, url: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDesktopComponent(&self, url: &windows_core::BSTR, r#type: &windows_core::BSTR, left: *const windows::Win32::System::Variant::VARIANT, top: *const windows::Win32::System::Variant::VARIANT, width: *const windows::Win32::System::Variant::VARIANT, height: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSubscribed(&self, url: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn NavigateAndFind(&self, url: &windows_core::BSTR, strquery: &windows_core::BSTR, vartargetframe: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportExportFavorites(&self, fimport: windows::Win32::Foundation::VARIANT_BOOL, strimpexppath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoCompleteSaveForm(&self, form: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoScan(&self, strsearch: &windows_core::BSTR, strfailureurl: &windows_core::BSTR, pvartargetframe: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoCompleteAttach(&self, reserved: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowBrowserUI(&self, bstrname: &windows_core::BSTR, pvarin: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IShellUIHelper2_Impl for ShellContractMock_Impl {
    fn AddSearchProvider(&self, url: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunOnceShown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SkipRunOnce(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CustomizeSettings(&self, fsqm: windows::Win32::Foundation::VARIANT_BOOL, fphishing: windows::Win32::Foundation::VARIANT_BOOL, bstrlocale: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SqmEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn PhishingEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn BrandImageUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SkipTabsWelcome(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiagnoseConnection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CustomizeClearType(&self, fset: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSearchProviderInstalled(&self, url: &windows_core::BSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsSearchMigrated(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DefaultSearchProvider(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RunOnceRequiredSettingsComplete(&self, fcomplete: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunOnceHasShown(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SearchGuideUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IShellUIHelper3_Impl for ShellContractMock_Impl {
    fn AddService(&self, url: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsServiceInstalled(&self, url: &windows_core::BSTR, verb: &windows_core::BSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn InPrivateFilteringEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn AddToFavoritesBar(&self, url: &windows_core::BSTR, title: &windows_core::BSTR, r#type: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BuildNewTabPage(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecentlyClosedVisible(&self, fvisible: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActivitiesVisible(&self, fvisible: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContentDiscoveryReset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSuggestedSitesEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn EnableSuggestedSites(&self, fenable: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NavigateToSuggestedSites(&self, bstrrelativeurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowTabsHelp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowInPrivateHelp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellUIHelper4_Impl for ShellContractMock_Impl {
    fn msIsSiteMode(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn msSiteModeShowThumbBar(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeAddThumbBarButton(&self, bstriconurl: &windows_core::BSTR, bstrtooltip: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn msSiteModeUpdateThumbBarButton(&self, buttonid: &windows::Win32::System::Variant::VARIANT, fenabled: windows::Win32::Foundation::VARIANT_BOOL, fvisible: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeSetIconOverlay(&self, iconurl: &windows_core::BSTR, pvardescription: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeClearIconOverlay(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msAddSiteMode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeCreateJumpList(&self, bstrheader: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeAddJumpListItem(&self, bstrname: &windows_core::BSTR, bstractionuri: &windows_core::BSTR, bstriconuri: &windows_core::BSTR, pvarwindowtype: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeClearJumpList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeShowJumpList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeAddButtonStyle(&self, uibuttonid: &windows::Win32::System::Variant::VARIANT, bstriconurl: &windows_core::BSTR, bstrtooltip: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn msSiteModeShowButtonStyle(&self, uibuttonid: &windows::Win32::System::Variant::VARIANT, uistyleid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msIsSiteModeFirstRun(&self, fpreservestate: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn msAddTrackingProtectionList(&self, url: &windows_core::BSTR, bstrfiltername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msTrackingProtectionEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn msActiveXFilteringEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IShellUIHelper5_Impl for ShellContractMock_Impl {
    fn msProvisionNetworks(&self, bstrprovisioningxml: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn msReportSafeUrl(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeRefreshBadge(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msSiteModeClearBadge(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msDiagnoseConnectionUILess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msLaunchNetworkClientHelp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msChangeDefaultBrowser(&self, fchange: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellUIHelper6_Impl for ShellContractMock_Impl {
    fn msStopPeriodicTileUpdate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msStartPeriodicTileUpdate(&self, pollinguris: &windows::Win32::System::Variant::VARIANT, starttime: &windows::Win32::System::Variant::VARIANT, uiupdaterecurrence: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msStartPeriodicTileUpdateBatch(&self, pollinguris: &windows::Win32::System::Variant::VARIANT, starttime: &windows::Win32::System::Variant::VARIANT, uiupdaterecurrence: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msClearTile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msEnableTileNotificationQueue(&self, fchange: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msPinnedSiteState(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn msEnableTileNotificationQueueForSquare150x150(&self, fchange: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msEnableTileNotificationQueueForWide310x150(&self, fchange: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msEnableTileNotificationQueueForSquare310x310(&self, fchange: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msScheduledTileNotification(&self, bstrnotificationxml: &windows_core::BSTR, bstrnotificationid: &windows_core::BSTR, bstrnotificationtag: &windows_core::BSTR, starttime: &windows::Win32::System::Variant::VARIANT, expirationtime: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msRemoveScheduledTileNotification(&self, bstrnotificationid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msStartPeriodicBadgeUpdate(&self, pollinguri: &windows_core::BSTR, starttime: &windows::Win32::System::Variant::VARIANT, uiupdaterecurrence: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msStopPeriodicBadgeUpdate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn msLaunchInternetOptions(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellUIHelper7_Impl for ShellContractMock_Impl {
    fn SetExperimentalFlag(&self, bstrflagstring: &windows_core::BSTR, vfflag: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExperimentalFlag(&self, bstrflagstring: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetExperimentalValue(&self, bstrvaluestring: &windows_core::BSTR, dwvalue: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExperimentalValue(&self, bstrvaluestring: &windows_core::BSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ResetAllExperimentalFlagsAndValues(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNeedIEAutoLaunchFlag(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetNeedIEAutoLaunchFlag(&self, bstrurl: &windows_core::BSTR, flag: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasNeedIEAutoLaunchFlag(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn LaunchIE(&self, bstrurl: &windows_core::BSTR, automated: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellUIHelper8_Impl for ShellContractMock_Impl {
    fn GetCVListData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCVListLocalData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetEMIEListData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetEMIEListLocalData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn OpenFavoritesPane(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenFavoritesSettings(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LaunchInHVSI(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellUIHelper9_Impl for ShellContractMock_Impl {
    fn GetOSSku(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IShellView_Impl for ShellContractMock_Impl {
    fn TranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn EnableModeless(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UIActivate(&self, ustate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateViewWindow(&self, psvprevious: windows_core::Ref<'_, IShellView>, pfs: *const FOLDERSETTINGS, psb: windows_core::Ref<'_, IShellBrowser>, prcview: *const windows::Win32::Foundation::RECT) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn DestroyViewWindow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentInfo(&self) -> windows_core::Result<FOLDERSETTINGS> {
        self.not_implemented()
    }
    fn AddPropertySheetPages(&self, dwreserved: u32, pfn: windows::Win32::UI::Controls::LPFNSVADDPROPSHEETPAGE, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveViewState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectItem(&self, pidlitem: *const Common::ITEMIDLIST, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemObject(&self, uitem: &_SVGIO, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellView2_Impl for ShellContractMock_Impl {
    fn GetView(&self, pvid: *mut windows_core::GUID, uview: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateViewWindow2(&self, lpparams: *const SV2CVW2_PARAMS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleRename(&self, pidlnew: *const Common::ITEMIDLIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectAndPositionItem(&self, pidlitem: *const Common::ITEMIDLIST, uflags: u32, ppt: *const windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShellView3_Impl for ShellContractMock_Impl {
    fn CreateViewWindow3(&self, psbowner: windows_core::Ref<'_, IShellBrowser>, psvprev: windows_core::Ref<'_, IShellView>, dwviewflags: u32, dwmask: FOLDERFLAGS, dwflags: FOLDERFLAGS, fvmode: FOLDERVIEWMODE, pvid: *const windows_core::GUID, prcview: *const windows::Win32::Foundation::RECT) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
}

impl IShellWindows_Impl for ShellContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Register(&self, pid: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, hwnd: i32, swclass: ShellWindowTypeConstants) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RegisterPending(&self, lthreadid: i32, pvarloc: *const windows::Win32::System::Variant::VARIANT, pvarlocroot: *const windows::Win32::System::Variant::VARIANT, swclass: ShellWindowTypeConstants) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Revoke(&self, lcookie: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNavigate(&self, lcookie: i32, pvarloc: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivated(&self, lcookie: i32, factive: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindWindowSW(&self, pvarloc: *const windows::Win32::System::Variant::VARIANT, pvarlocroot: *const windows::Win32::System::Variant::VARIANT, swclass: ShellWindowTypeConstants, phwnd: *mut i32, swfwoptions: ShellWindowFindWindowOptions) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn OnCreated(&self, lcookie: i32, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessAttachDetach(&self, fattach: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISortColumnArray_Impl for ShellContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32, sortcolumn: *mut SORTCOLUMN) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSortType(&self) -> windows_core::Result<SORT_ORDER_TYPE> {
        self.not_implemented()
    }
}

impl IStartMenuPinnedList_Impl for ShellContractMock_Impl {
    fn RemoveFromList(&self, pitem: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStorageProviderBanners_Impl for ShellContractMock_Impl {
    fn SetBanner(&self, provideridentity: &windows_core::PCWSTR, subscriptionid: &windows_core::PCWSTR, contentid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearBanner(&self, provideridentity: &windows_core::PCWSTR, subscriptionid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearAllBanners(&self, provideridentity: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBanner(&self, provideridentity: &windows_core::PCWSTR, subscriptionid: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IStorageProviderCopyHook_Impl for ShellContractMock_Impl {
    fn CopyCallback(&self, hwnd: windows::Win32::Foundation::HWND, operation: u32, flags: u32, srcfile: &windows_core::PCWSTR, srcattribs: u32, destfile: &windows_core::PCWSTR, destattribs: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IStorageProviderHandler_Impl for ShellContractMock_Impl {
    fn GetPropertyHandlerFromPath(&self, path: &windows_core::PCWSTR) -> windows_core::Result<IStorageProviderPropertyHandler> {
        self.not_implemented()
    }
    fn GetPropertyHandlerFromUri(&self, uri: &windows_core::PCWSTR) -> windows_core::Result<IStorageProviderPropertyHandler> {
        self.not_implemented()
    }
    fn GetPropertyHandlerFromFileId(&self, fileid: &windows_core::PCWSTR) -> windows_core::Result<IStorageProviderPropertyHandler> {
        self.not_implemented()
    }
}

impl IStorageProviderPropertyHandler_Impl for ShellContractMock_Impl {
    fn RetrieveProperties(&self, propertiestoretrieve: *const windows::Win32::Foundation::PROPERTYKEY, propertiestoretrievecount: u32) -> windows_core::Result<PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn SaveProperties(&self, propertiestosave: windows_core::Ref<'_, PropertiesSystem::IPropertyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamAsync_Impl for ShellContractMock_Impl {
    fn ReadAsync(&self, pv: *mut core::ffi::c_void, cb: u32, pcbread: *mut u32, lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteAsync(&self, lpbuffer: *const core::ffi::c_void, cb: u32, pcbwritten: *mut u32, lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OverlappedResult(&self, lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED, lpnumberofbytestransferred: *mut u32, bwait: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelIo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamUnbufferedInfo_Impl for ShellContractMock_Impl {
    fn GetSectorSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISuspensionDependencyManager_Impl for ShellContractMock_Impl {
    fn RegisterAsChild(&self, processhandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GroupChildWithParent(&self, childprocesshandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UngroupChildFromParent(&self, childprocesshandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrConflict_Impl for ShellContractMock_Impl {
    fn GetProperty(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetConflictIdInfo(&self) -> windows_core::Result<SYNCMGR_CONFLICT_ID_INFO> {
        self.not_implemented()
    }
    fn GetItemsArray(&self) -> windows_core::Result<ISyncMgrConflictItems> {
        self.not_implemented()
    }
    fn Resolve(&self, presolveinfo: windows_core::Ref<'_, ISyncMgrConflictResolveInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResolutionHandler(&self, riid: *const windows_core::GUID, ppvresolutionhandler: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrConflictFolder_Impl for ShellContractMock_Impl {
    fn GetConflictIDList(&self, pconflict: windows_core::Ref<'_, ISyncMgrConflict>) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
}

impl ISyncMgrConflictItems_Impl for ShellContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItem(&self, iindex: u32, piteminfo: *mut CONFIRM_CONFLICT_ITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrConflictPresenter_Impl for ShellContractMock_Impl {
    fn PresentConflict(&self, pconflict: windows_core::Ref<'_, ISyncMgrConflict>, presolveinfo: windows_core::Ref<'_, ISyncMgrConflictResolveInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrConflictResolutionItems_Impl for ShellContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItem(&self, iindex: u32) -> windows_core::Result<CONFIRM_CONFLICT_RESULT_INFO> {
        self.not_implemented()
    }
}

impl ISyncMgrConflictResolveInfo_Impl for ShellContractMock_Impl {
    fn GetIterationInfo(&self, pncurrentconflict: *mut u32, pcconflicts: *mut u32, pcremainingforapplytoall: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresenterNextStep(&self) -> windows_core::Result<SYNCMGR_PRESENTER_NEXT_STEP> {
        self.not_implemented()
    }
    fn GetPresenterChoice(&self, pnpresenterchoice: *mut SYNCMGR_PRESENTER_CHOICE, pfapplytoall: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemChoiceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItemChoice(&self, ichoice: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPresenterNextStep(&self, npresenternextstep: SYNCMGR_PRESENTER_NEXT_STEP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPresenterChoice(&self, npresenterchoice: SYNCMGR_PRESENTER_CHOICE, fapplytoall: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetItemChoices(&self, prgiconflictitemindexes: *mut u32, cchoices: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrConflictStore_Impl for ShellContractMock_Impl {
    fn EnumConflicts(&self, pszhandlerid: &windows_core::PCWSTR, pszitemid: &windows_core::PCWSTR) -> windows_core::Result<IEnumSyncMgrConflict> {
        self.not_implemented()
    }
    fn BindToConflict(&self, pconflictidinfo: *const SYNCMGR_CONFLICT_ID_INFO, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveConflicts(&self, rgconflictidinfo: *const SYNCMGR_CONFLICT_ID_INFO, cconflicts: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCount(&self, pszhandlerid: &windows_core::PCWSTR, pszitemid: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISyncMgrControl_Impl for ShellContractMock_Impl {
    fn StartHandlerSync(&self, pszhandlerid: &windows_core::PCWSTR, hwndowner: windows::Win32::Foundation::HWND, punk: windows_core::Ref<'_, windows_core::IUnknown>, nsynccontrolflags: SYNCMGR_SYNC_CONTROL_FLAGS, presult: windows_core::Ref<'_, ISyncMgrSyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartItemSync(&self, pszhandlerid: &windows_core::PCWSTR, ppszitemids: *const windows_core::PCWSTR, citems: u32, hwndowner: windows::Win32::Foundation::HWND, punk: windows_core::Ref<'_, windows_core::IUnknown>, nsynccontrolflags: SYNCMGR_SYNC_CONTROL_FLAGS, presult: windows_core::Ref<'_, ISyncMgrSyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartSyncAll(&self, hwndowner: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopHandlerSync(&self, pszhandlerid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopItemSync(&self, pszhandlerid: &windows_core::PCWSTR, ppszitemids: *const windows_core::PCWSTR, citems: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopSyncAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateHandlerCollection(&self, rclsidcollectionid: *const windows_core::GUID, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateHandler(&self, pszhandlerid: &windows_core::PCWSTR, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateItem(&self, pszhandlerid: &windows_core::PCWSTR, pszitemid: &windows_core::PCWSTR, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateEvents(&self, pszhandlerid: &windows_core::PCWSTR, pszitemid: &windows_core::PCWSTR, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateConflict(&self, pszhandlerid: &windows_core::PCWSTR, pszitemid: &windows_core::PCWSTR, pconflict: windows_core::Ref<'_, ISyncMgrConflict>, nreason: SYNCMGR_UPDATE_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateConflicts(&self, pszhandlerid: &windows_core::PCWSTR, pszitemid: &windows_core::PCWSTR, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateHandler(&self, factivate: windows_core::BOOL, pszhandlerid: &windows_core::PCWSTR, hwndowner: windows::Win32::Foundation::HWND, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableHandler(&self, fenable: windows_core::BOOL, pszhandlerid: &windows_core::PCWSTR, hwndowner: windows::Win32::Foundation::HWND, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableItem(&self, fenable: windows_core::BOOL, pszhandlerid: &windows_core::PCWSTR, pszitemid: &windows_core::PCWSTR, hwndowner: windows::Win32::Foundation::HWND, ncontrolflags: SYNCMGR_CONTROL_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrEnumItems_Impl for ShellContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut SYNCMGRITEM, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ISyncMgrEnumItems> {
        self.not_implemented()
    }
}

impl ISyncMgrEvent_Impl for ShellContractMock_Impl {
    fn GetEventID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetHandlerID(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetItemID(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLevel(&self) -> windows_core::Result<SYNCMGR_EVENT_LEVEL> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<SYNCMGR_EVENT_FLAGS> {
        self.not_implemented()
    }
    fn GetTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLinkText(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLinkReference(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetContext(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISyncMgrEventLinkUIOperation_Impl for ShellContractMock_Impl {
    fn Init(&self, rguideventid: *const windows_core::GUID, pevent: windows_core::Ref<'_, ISyncMgrEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrUIOperation_Impl for ShellContractMock_Impl {
    fn Run(&self, hwndowner: windows::Win32::Foundation::HWND) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ISyncMgrEventStore_Impl for ShellContractMock_Impl {
    fn GetEventEnumerator(&self) -> windows_core::Result<IEnumSyncMgrEvents> {
        self.not_implemented()
    }
    fn GetEventCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEvent(&self, rguideventid: *const windows_core::GUID) -> windows_core::Result<ISyncMgrEvent> {
        self.not_implemented()
    }
    fn RemoveEvent(&self, pguideventids: *const windows_core::GUID, cevents: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrHandler_Impl for ShellContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetHandlerInfo(&self) -> windows_core::Result<ISyncMgrHandlerInfo> {
        self.not_implemented()
    }
    fn GetObject(&self, rguidobjectid: *const windows_core::GUID, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapabilities(&self) -> windows_core::Result<SYNCMGR_HANDLER_CAPABILITIES> {
        self.not_implemented()
    }
    fn GetPolicies(&self) -> windows_core::Result<SYNCMGR_HANDLER_POLICIES> {
        self.not_implemented()
    }
    fn Activate(&self, factivate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Synchronize(&self, ppszitemids: *const windows_core::PCWSTR, citems: u32, hwndowner: windows::Win32::Foundation::HWND, psessioncreator: windows_core::Ref<'_, ISyncMgrSessionCreator>, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrHandlerCollection_Impl for ShellContractMock_Impl {
    fn GetHandlerEnumerator(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString> {
        self.not_implemented()
    }
    fn BindToHandler(&self, pszhandlerid: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrHandlerInfo_Impl for ShellContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<SYNCMGR_HANDLER_TYPE> {
        self.not_implemented()
    }
    fn GetTypeLabel(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetComment(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLastSyncTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn IsActive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsConnected(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrRegister_Impl for ShellContractMock_Impl {
    fn RegisterSyncMgrHandler(&self, clsidhandler: *const windows_core::GUID, pwszdescription: &windows_core::PCWSTR, dwsyncmgrregisterflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterSyncMgrHandler(&self, clsidhandler: *const windows_core::GUID, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHandlerRegistrationInfo(&self, clsidhandler: *const windows_core::GUID, pdwsyncmgrregisterflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrResolutionHandler_Impl for ShellContractMock_Impl {
    fn QueryAbilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn KeepOther(&self, psiother: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<SYNCMGR_RESOLUTION_FEEDBACK> {
        self.not_implemented()
    }
    fn KeepRecent(&self) -> windows_core::Result<SYNCMGR_RESOLUTION_FEEDBACK> {
        self.not_implemented()
    }
    fn RemoveFromSyncSet(&self) -> windows_core::Result<SYNCMGR_RESOLUTION_FEEDBACK> {
        self.not_implemented()
    }
    fn KeepItems(&self, parray: windows_core::Ref<'_, ISyncMgrConflictResolutionItems>) -> windows_core::Result<SYNCMGR_RESOLUTION_FEEDBACK> {
        self.not_implemented()
    }
}

impl ISyncMgrScheduleWizardUIOperation_Impl for ShellContractMock_Impl {
    fn InitWizard(&self, pszhandlerid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrSessionCreator_Impl for ShellContractMock_Impl {
    fn CreateSession(&self, pszhandlerid: &windows_core::PCWSTR, ppszitemids: *const windows_core::PCWSTR, citems: u32) -> windows_core::Result<ISyncMgrSyncCallback> {
        self.not_implemented()
    }
}

impl ISyncMgrSyncCallback_Impl for ShellContractMock_Impl {
    fn ReportProgress(&self, pszitemid: &windows_core::PCWSTR, pszprogresstext: &windows_core::PCWSTR, nstatus: SYNCMGR_PROGRESS_STATUS, ucurrentstep: u32, umaxstep: u32, pncancelrequest: *mut SYNCMGR_CANCEL_REQUEST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHandlerProgressText(&self, pszprogresstext: &windows_core::PCWSTR, pncancelrequest: *mut SYNCMGR_CANCEL_REQUEST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportEvent(&self, pszitemid: &windows_core::PCWSTR, nlevel: SYNCMGR_EVENT_LEVEL, nflags: SYNCMGR_EVENT_FLAGS, pszname: &windows_core::PCWSTR, pszdescription: &windows_core::PCWSTR, pszlinktext: &windows_core::PCWSTR, pszlinkreference: &windows_core::PCWSTR, pszcontext: &windows_core::PCWSTR) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn CanContinue(&self, pszitemid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryForAdditionalItems(&self, ppenumitemids: windows_core::OutRef<'_, windows::Win32::System::Com::IEnumString>, ppenumpunks: windows_core::OutRef<'_, windows::Win32::System::Com::IEnumUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddItemToSession(&self, pszitemid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddIUnknownToSession(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProposeItem(&self, pnewitem: windows_core::Ref<'_, ISyncMgrSyncItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitItem(&self, pszitemid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportManualSync(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrSyncItem_Impl for ShellContractMock_Impl {
    fn GetItemID(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetItemInfo(&self) -> windows_core::Result<ISyncMgrSyncItemInfo> {
        self.not_implemented()
    }
    fn GetObject(&self, rguidobjectid: *const windows_core::GUID, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapabilities(&self) -> windows_core::Result<SYNCMGR_ITEM_CAPABILITIES> {
        self.not_implemented()
    }
    fn GetPolicies(&self) -> windows_core::Result<SYNCMGR_ITEM_POLICIES> {
        self.not_implemented()
    }
    fn Enable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrSyncItemContainer_Impl for ShellContractMock_Impl {
    fn GetSyncItem(&self, pszitemid: &windows_core::PCWSTR) -> windows_core::Result<ISyncMgrSyncItem> {
        self.not_implemented()
    }
    fn GetSyncItemEnumerator(&self) -> windows_core::Result<IEnumSyncMgrSyncItems> {
        self.not_implemented()
    }
    fn GetSyncItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISyncMgrSyncItemInfo_Impl for ShellContractMock_Impl {
    fn GetTypeLabel(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetComment(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLastSyncTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn IsEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsConnected(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ISyncMgrSyncResult_Impl for ShellContractMock_Impl {
    fn Result(&self, nstatus: SYNCMGR_PROGRESS_STATUS, cerror: u32, cconflicts: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrSynchronize_Impl for ShellContractMock_Impl {
    fn Initialize(&self, dwreserved: u32, dwsyncmgrflags: u32, cbcookie: u32, lpcookie: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHandlerInfo(&self) -> windows_core::Result<*mut SYNCMGRHANDLERINFO> {
        self.not_implemented()
    }
    fn EnumSyncMgrItems(&self) -> windows_core::Result<ISyncMgrEnumItems> {
        self.not_implemented()
    }
    fn GetItemObject(&self, itemid: *const windows_core::GUID, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowProperties(&self, hwndparent: windows::Win32::Foundation::HWND, itemid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProgressCallback(&self, lpcallback: windows_core::Ref<'_, ISyncMgrSynchronizeCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareForSync(&self, cbnumitems: u32, pitemids: *const windows_core::GUID, hwndparent: windows::Win32::Foundation::HWND, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Synchronize(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetItemStatus(&self, pitemid: *const windows_core::GUID, dwsyncmgrstatus: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowError(&self, hwndparent: windows::Win32::Foundation::HWND, errorid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrSynchronizeCallback_Impl for ShellContractMock_Impl {
    fn ShowPropertiesCompleted(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareForSyncCompleted(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SynchronizeCompleted(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowErrorCompleted(&self, hr: windows_core::HRESULT, citems: u32, pitemids: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableModeless(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Progress(&self, itemid: *const windows_core::GUID, psyncprogressitem: *const SYNCMGRPROGRESSITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogError(&self, dwerrorlevel: u32, pszerrortext: &windows_core::PCWSTR, psynclogerror: *const SYNCMGRLOGERRORINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteLogError(&self, errorid: *const windows_core::GUID, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EstablishConnection(&self, pwszconnection: &windows_core::PCWSTR, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMgrSynchronizeInvoke_Impl for ShellContractMock_Impl {
    fn UpdateItems(&self, dwinvokeflags: u32, clsid: *const windows_core::GUID, cbcookie: u32, pcookie: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskbarList_Impl for ShellContractMock_Impl {
    fn HrInit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTab(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteTab(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateTab(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActiveAlt(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskbarList2_Impl for ShellContractMock_Impl {
    fn MarkFullscreenWindow(&self, hwnd: windows::Win32::Foundation::HWND, ffullscreen: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskbarList3_Impl for ShellContractMock_Impl {
    fn SetProgressValue(&self, hwnd: windows::Win32::Foundation::HWND, ullcompleted: u64, ulltotal: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProgressState(&self, hwnd: windows::Win32::Foundation::HWND, tbpflags: TBPFLAG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterTab(&self, hwndtab: windows::Win32::Foundation::HWND, hwndmdi: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterTab(&self, hwndtab: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTabOrder(&self, hwndtab: windows::Win32::Foundation::HWND, hwndinsertbefore: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTabActive(&self, hwndtab: windows::Win32::Foundation::HWND, hwndmdi: windows::Win32::Foundation::HWND, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThumbBarAddButtons(&self, hwnd: windows::Win32::Foundation::HWND, cbuttons: u32, pbutton: *const THUMBBUTTON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThumbBarUpdateButtons(&self, hwnd: windows::Win32::Foundation::HWND, cbuttons: u32, pbutton: *const THUMBBUTTON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThumbBarSetImageList(&self, hwnd: windows::Win32::Foundation::HWND, himl: windows::Win32::UI::Controls::HIMAGELIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOverlayIcon(&self, hwnd: windows::Win32::Foundation::HWND, hicon: windows::Win32::UI::WindowsAndMessaging::HICON, pszdescription: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetThumbnailTooltip(&self, hwnd: windows::Win32::Foundation::HWND, psztip: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetThumbnailClip(&self, hwnd: windows::Win32::Foundation::HWND, prcclip: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskbarList4_Impl for ShellContractMock_Impl {
    fn SetTabProperties(&self, hwndtab: windows::Win32::Foundation::HWND, stpflags: STPFLAG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThumbnailCache_Impl for ShellContractMock_Impl {
    fn GetThumbnail(&self, pshellitem: windows_core::Ref<'_, IShellItem>, cxyrequestedthumbsize: u32, flags: WTS_FLAGS, ppvthumb: windows_core::OutRef<'_, ISharedBitmap>, poutflags: *mut WTS_CACHEFLAGS, pthumbnailid: *mut WTS_THUMBNAILID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThumbnailByID(&self, thumbnailid: &WTS_THUMBNAILID, cxyrequestedthumbsize: u32, ppvthumb: windows_core::OutRef<'_, ISharedBitmap>, poutflags: *mut WTS_CACHEFLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThumbnailCachePrimer_Impl for ShellContractMock_Impl {
    fn PageInThumbnail(&self, psi: windows_core::Ref<'_, IShellItem>, wtsflags: WTS_FLAGS, cxyrequestedthumbsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThumbnailCapture_Impl for ShellContractMock_Impl {
    fn CaptureThumbnail(&self, pmaxsize: *const windows::Win32::Foundation::SIZE, phtmldoc2: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP> {
        self.not_implemented()
    }
}

impl IThumbnailHandlerFactory_Impl for ShellContractMock_Impl {
    fn GetThumbnailHandler(&self, pidlchild: *const Common::ITEMIDLIST, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThumbnailProvider_Impl for ShellContractMock_Impl {
    fn GetThumbnail(&self, cx: u32, phbmp: *mut windows::Win32::Graphics::Gdi::HBITMAP, pdwalpha: *mut WTS_ALPHATYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThumbnailSettings_Impl for ShellContractMock_Impl {
    fn SetContext(&self, dwcontext: WTS_CONTEXTFLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThumbnailStreamCache_Impl for ShellContractMock_Impl {
    fn GetThumbnailStream(&self, path: &windows_core::PCWSTR, cacheid: u64, options: ThumbnailStreamCacheOptions, requestedthumbnailsize: u32, thumbnailsize: *mut windows::Win32::Foundation::SIZE, thumbnailstream: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetThumbnailStream(&self, path: &windows_core::PCWSTR, cacheid: u64, thumbnailsize: &windows::Win32::Foundation::SIZE, thumbnailstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITrackShellMenu_Impl for ShellContractMock_Impl {
    fn SetObscured(&self, hwndtb: windows::Win32::Foundation::HWND, punkband: windows_core::Ref<'_, windows_core::IUnknown>, dwsmsetflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Popup(&self, hwnd: windows::Win32::Foundation::HWND, ppt: *mut windows::Win32::Foundation::POINTL, prcexclude: *mut windows::Win32::Foundation::RECTL, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITranscodeImage_Impl for ShellContractMock_Impl {
    fn TranscodeImage(&self, pshellitem: windows_core::Ref<'_, IShellItem>, uimaxwidth: u32, uimaxheight: u32, flags: u32, pvimage: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, puiwidth: *mut u32, puiheight: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransferAdviseSink_Impl for ShellContractMock_Impl {
    fn UpdateProgress(&self, ullsizecurrent: u64, ullsizetotal: u64, nfilescurrent: i32, nfilestotal: i32, nfolderscurrent: i32, nfolderstotal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateTransferState(&self, ts: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConfirmOverwrite(&self, psisource: windows_core::Ref<'_, IShellItem>, psidestparent: windows_core::Ref<'_, IShellItem>, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConfirmEncryptionLoss(&self, psisource: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileFailure(&self, psi: windows_core::Ref<'_, IShellItem>, pszitem: &windows_core::PCWSTR, hrerror: windows_core::HRESULT, pszrename: windows_core::PWSTR, cchrename: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubStreamFailure(&self, psi: windows_core::Ref<'_, IShellItem>, pszstreamname: &windows_core::PCWSTR, hrerror: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertyFailure(&self, psi: windows_core::Ref<'_, IShellItem>, pkey: *const windows::Win32::Foundation::PROPERTYKEY, hrerror: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransferDestination_Impl for ShellContractMock_Impl {
    fn Advise(&self, psink: windows_core::Ref<'_, ITransferAdviseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateItem(&self, pszname: &windows_core::PCWSTR, dwattributes: u32, ullsize: u64, flags: u32, riiditem: *const windows_core::GUID, ppvitem: *mut *mut core::ffi::c_void, riidresources: *const windows_core::GUID, ppvresources: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransferSource_Impl for ShellContractMock_Impl {
    fn Advise(&self, psink: windows_core::Ref<'_, ITransferAdviseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperties(&self, pproparray: windows_core::Ref<'_, PropertiesSystem::IPropertyChangeArray>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenItem(&self, psi: windows_core::Ref<'_, IShellItem>, flags: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveItem(&self, psi: windows_core::Ref<'_, IShellItem>, psiparentdst: windows_core::Ref<'_, IShellItem>, psznamedst: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn RecycleItem(&self, psisource: windows_core::Ref<'_, IShellItem>, psiparentdest: windows_core::Ref<'_, IShellItem>, flags: u32) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn RemoveItem(&self, psisource: windows_core::Ref<'_, IShellItem>, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenameItem(&self, psisource: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn LinkItem(&self, psisource: windows_core::Ref<'_, IShellItem>, psiparentdest: windows_core::Ref<'_, IShellItem>, psznewname: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn ApplyPropertiesToItem(&self, psisource: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<IShellItem> {
        self.not_implemented()
    }
    fn GetDefaultDestinationName(&self, psisource: windows_core::Ref<'_, IShellItem>, psiparentdest: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn EnterFolder(&self, psichildfolderdest: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LeaveFolder(&self, psichildfolderdest: windows_core::Ref<'_, IShellItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITravelEntry_Impl for ShellContractMock_Impl {
    fn Invoke(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, fislocalanchor: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPidl(&self) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
}

impl ITravelLog_Impl for ShellContractMock_Impl {
    fn AddEntry(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, fislocalanchor: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateEntry(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, fislocalanchor: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateExternal(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, punkhlbrowsecontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Travel(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, ioffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTravelEntry(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, ioffset: i32, ppte: windows_core::OutRef<'_, ITravelEntry>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindTravelEntry(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, pidl: *const Common::ITEMIDLIST) -> windows_core::Result<ITravelEntry> {
        self.not_implemented()
    }
    fn GetToolTipText(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, ioffset: i32, idstemplate: i32, pwztext: windows_core::PWSTR, cchtext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertMenuEntries(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, npos: i32, idfirst: i32, idlast: i32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ITravelLog> {
        self.not_implemented()
    }
    fn CountEntries(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Revert(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITravelLogClient_Impl for ShellContractMock_Impl {
    fn FindWindowByIndex(&self, dwid: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetWindowData(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, pwindata: *mut WINDOWDATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadHistoryPosition(&self, pszurllocation: &windows_core::PCWSTR, dwposition: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITravelLogEntry_Impl for ShellContractMock_Impl {
    fn GetTitle(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetURL(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ITravelLogStg_Impl for ShellContractMock_Impl {
    fn CreateEntry(&self, pszurl: &windows_core::PCWSTR, psztitle: &windows_core::PCWSTR, ptlerelativeto: windows_core::Ref<'_, ITravelLogEntry>, fprepend: windows_core::BOOL) -> windows_core::Result<ITravelLogEntry> {
        self.not_implemented()
    }
    fn TravelTo(&self, ptle: windows_core::Ref<'_, ITravelLogEntry>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumEntries(&self, flags: TLENUMF) -> windows_core::Result<IEnumTravelLogEntry> {
        self.not_implemented()
    }
    fn FindEntries(&self, flags: TLENUMF, pszurl: &windows_core::PCWSTR) -> windows_core::Result<IEnumTravelLogEntry> {
        self.not_implemented()
    }
    fn GetCount(&self, flags: TLENUMF) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveEntry(&self, ptle: windows_core::Ref<'_, ITravelLogEntry>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRelativeEntry(&self, ioffset: i32) -> windows_core::Result<ITravelLogEntry> {
        self.not_implemented()
    }
}

impl ITrayDeskBand_Impl for ShellContractMock_Impl {
    fn ShowDeskBand(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HideDeskBand(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDeskBandShown(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeskBandRegistrationChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IURLSearchHook_Impl for ShellContractMock_Impl {
    fn Translate(&self, pwszsearchurl: windows_core::PWSTR, cchbuffersize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IURLSearchHook2_Impl for ShellContractMock_Impl {
    fn TranslateWithSearchContext(&self, pwszsearchurl: windows_core::PWSTR, cchbuffersize: u32, psearchcontext: windows_core::Ref<'_, ISearchContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUniformResourceLocatorA_Impl for ShellContractMock_Impl {
    fn SetURL(&self, pcszurl: &windows_core::PCSTR, dwinflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetURL(&self) -> windows_core::Result<windows_core::PSTR> {
        self.not_implemented()
    }
    fn InvokeCommand(&self, purlici: *mut URLINVOKECOMMANDINFOA) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUniformResourceLocatorW_Impl for ShellContractMock_Impl {
    fn SetURL(&self, pcszurl: &windows_core::PCWSTR, dwinflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetURL(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn InvokeCommand(&self, purlici: *mut URLINVOKECOMMANDINFOW) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateIDList_Impl for ShellContractMock_Impl {
    fn Update(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pidlin: *const Common::ITEMIDLIST) -> windows_core::Result<*mut Common::ITEMIDLIST> {
        self.not_implemented()
    }
}

impl IUserAccountChangeCallback_Impl for ShellContractMock_Impl {
    fn OnPictureChange(&self, pszusername: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUserNotification_Impl for ShellContractMock_Impl {
    fn SetBalloonInfo(&self, psztitle: &windows_core::PCWSTR, psztext: &windows_core::PCWSTR, dwinfoflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBalloonRetry(&self, dwshowtime: u32, dwinterval: u32, cretrycount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIconInfo(&self, hicon: windows::Win32::UI::WindowsAndMessaging::HICON, psztooltip: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Show(&self, pqc: windows_core::Ref<'_, IQueryContinue>, dwcontinuepollinterval: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlaySound(&self, pszsoundname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUserNotification2_Impl for ShellContractMock_Impl {
    fn SetBalloonInfo(&self, psztitle: &windows_core::PCWSTR, psztext: &windows_core::PCWSTR, dwinfoflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBalloonRetry(&self, dwshowtime: u32, dwinterval: u32, cretrycount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIconInfo(&self, hicon: windows::Win32::UI::WindowsAndMessaging::HICON, psztooltip: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Show(&self, pqc: windows_core::Ref<'_, IQueryContinue>, dwcontinuepollinterval: u32, psink: windows_core::Ref<'_, IUserNotificationCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlaySound(&self, pszsoundname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUserNotificationCallback_Impl for ShellContractMock_Impl {
    fn OnBalloonUserClick(&self, pt: *const windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLeftClick(&self, pt: *const windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnContextMenu(&self, pt: *const windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVirtualDesktopManager_Impl for ShellContractMock_Impl {
    fn IsWindowOnCurrentVirtualDesktop(&self, toplevelwindow: windows::Win32::Foundation::HWND) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetWindowDesktopId(&self, toplevelwindow: windows::Win32::Foundation::HWND) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn MoveWindowToDesktop(&self, toplevelwindow: windows::Win32::Foundation::HWND, desktopid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVisualProperties_Impl for ShellContractMock_Impl {
    fn SetWatermark(&self, hbmp: windows::Win32::Graphics::Gdi::HBITMAP, vpwf: VPWATERMARKFLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetColor(&self, vpcf: VPCOLORFLAGS, cr: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColor(&self, vpcf: VPCOLORFLAGS) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
    fn SetItemHeight(&self, cyiteminpixels: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFont(&self, plf: *const windows::Win32::Graphics::Gdi::LOGFONTW, bredraw: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFont(&self, plf: *mut windows::Win32::Graphics::Gdi::LOGFONTW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTheme(&self, pszsubappname: &windows_core::PCWSTR, pszsubidlist: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWebBrowser_Impl for ShellContractMock_Impl {
    fn GoBack(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GoForward(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GoHome(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GoSearch(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Navigate(&self, url: &windows_core::BSTR, flags: *const windows::Win32::System::Variant::VARIANT, targetframename: *const windows::Win32::System::Variant::VARIANT, postdata: *const windows::Win32::System::Variant::VARIANT, headers: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh2(&self, level: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Application(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Container(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Document(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn TopLevelContainer(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Left(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLeft(&self, left: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Top(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTop(&self, top: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWidth(&self, width: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHeight(&self, height: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocationName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LocationURL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Busy(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IWebBrowser2_Impl for ShellContractMock_Impl {
    fn Navigate2(&self, url: *const windows::Win32::System::Variant::VARIANT, flags: *const windows::Win32::System::Variant::VARIANT, targetframename: *const windows::Win32::System::Variant::VARIANT, postdata: *const windows::Win32::System::Variant::VARIANT, headers: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryStatusWB(&self, cmdid: windows::Win32::System::Ole::OLECMDID) -> windows_core::Result<windows::Win32::System::Ole::OLECMDF> {
        self.not_implemented()
    }
    fn ExecWB(&self, cmdid: windows::Win32::System::Ole::OLECMDID, cmdexecopt: windows::Win32::System::Ole::OLECMDEXECOPT, pvain: *const windows::Win32::System::Variant::VARIANT, pvaout: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowBrowserBar(&self, pvaclsid: *const windows::Win32::System::Variant::VARIANT, pvarshow: *const windows::Win32::System::Variant::VARIANT, pvarsize: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadyState(&self) -> windows_core::Result<windows::Win32::System::Ole::READYSTATE> {
        self.not_implemented()
    }
    fn Offline(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOffline(&self, boffline: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Silent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSilent(&self, bsilent: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterAsBrowser(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetRegisterAsBrowser(&self, bregister: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterAsDropTarget(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetRegisterAsDropTarget(&self, bregister: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TheaterMode(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetTheaterMode(&self, bregister: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddressBar(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAddressBar(&self, value: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resizable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetResizable(&self, value: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWebBrowserApp_Impl for ShellContractMock_Impl {
    fn Quit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientToWindow(&self, pcx: *mut i32, pcy: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutProperty(&self, property: &windows_core::BSTR, vtvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, property: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HWND(&self) -> windows_core::Result<windows::Win32::Foundation::SHANDLE_PTR> {
        self.not_implemented()
    }
    fn FullName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Visible(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetVisible(&self, value: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StatusBar(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetStatusBar(&self, value: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetStatusText(&self, statustext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ToolBar(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetToolBar(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MenuBar(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMenuBar(&self, value: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FullScreen(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetFullScreen(&self, bfullscreen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWebWizardExtension_Impl for ShellContractMock_Impl {
    fn SetInitialURL(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetErrorURL(&self, pszerrorurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWebWizardHost2_Impl for ShellContractMock_Impl {
    fn SignString(&self, value: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IWizardSite_Impl for ShellContractMock_Impl {
    fn GetPreviousPage(&self) -> windows_core::Result<windows::Win32::UI::Controls::HPROPSHEETPAGE> {
        self.not_implemented()
    }
    fn GetNextPage(&self) -> windows_core::Result<windows::Win32::UI::Controls::HPROPSHEETPAGE> {
        self.not_implemented()
    }
    fn GetCancelledPage(&self) -> windows_core::Result<windows::Win32::UI::Controls::HPROPSHEETPAGE> {
        self.not_implemented()
    }
}

#[test]
fn shell_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ShellContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<CIE4ConnectionPoint>();
            let _ = (interface.vtable().DoInvokeIE4)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DoInvokePIDLIE4)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConnectionPoint>();
            let _ = (interface.vtable().GetConnectionInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectionPointContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumConnections)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<DFConstraint>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<Folder>();
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Items)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParseName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NewFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveHere)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyHere)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDetailsOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<Folder2>();
            let _ = (interface.vtable().Self_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OfflineStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Synchronize)(interface.as_raw());
            let _ = (interface.vtable().HaveToShowWebViewBarricade)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DismissedWebViewBarricade)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<Folder3>();
            let _ = (interface.vtable().ShowWebViewBarricade)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowWebViewBarricade)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<FolderItem>();
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFileSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsBrowsable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModifyDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Verbs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeVerb)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<FolderItem2>();
            let _ = (interface.vtable().InvokeVerbEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExtendedProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<FolderItemVerb>();
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoIt)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<FolderItemVerbs>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<FolderItems>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<FolderItems2>();
            let _ = (interface.vtable().InvokeVerbEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<FolderItems3>();
            let _ = (interface.vtable().Filter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Verbs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IACList>();
            let _ = (interface.vtable().Expand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IACList2>();
            let _ = (interface.vtable().SetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibilityDockingService>();
            let _ = (interface.vtable().GetAvailableSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DockWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UndockWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibilityDockingServiceCallback>();
            let _ = (interface.vtable().Undocked)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibleObject>();
            let _ = (interface.vtable().SetAccessibleName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActionProgress>();
            let _ = (interface.vtable().Begin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateProgress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryCancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetCancel)(interface.as_raw());
            let _ = (interface.vtable().End)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActionProgressDialog>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAppActivationUIInfo>();
            let _ = (interface.vtable().GetMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInvokePoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShowCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShowUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppPublisher>();
            let _ = (interface.vtable().GetNumberOfCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOfApps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumApps)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppVisibility>();
            let _ = (interface.vtable().GetAppVisibilityOnMonitor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsLauncherVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppVisibilityEvents>();
            let _ = (interface.vtable().AppVisibilityOnMonitorChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LauncherVisibilityChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IApplicationActivationManager>();
            let _ = (interface.vtable().ActivateApplication)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateForFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateForProtocol)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IApplicationAssociationRegistration>();
            let _ = (interface.vtable().QueryCurrentDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryAppIsDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryAppIsDefaultAll)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAppAsDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAppAsDefaultAll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearUserAssociations)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IApplicationAssociationRegistrationUI>();
            let _ = (interface.vtable().LaunchAdvancedAssociationUI)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IApplicationDesignModeSettings>();
            let _ = (interface.vtable().SetNativeDisplaySize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScaleFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationViewState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ComputeApplicationSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsApplicationViewStateSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TriggerEdgeGesture)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IApplicationDesignModeSettings2>();
            let _ = (interface.vtable().SetNativeDisplayOrientation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationViewOrientation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAdjacentDisplayEdges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsOnLockScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationViewMinWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationSizeBounds)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetApplicationViewOrientation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IApplicationDestinations>();
            let _ = (interface.vtable().SetAppID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveDestination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllDestinations)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IApplicationDocumentLists>();
            let _ = (interface.vtable().SetAppID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAssocHandler>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUIName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsRecommended)(interface.as_raw());
            let _ = (interface.vtable().MakeDefault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateInvoker)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAssocHandlerInvoker>();
            let _ = (interface.vtable().SupportsSelection)(interface.as_raw());
            let _ = (interface.vtable().Invoke)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAttachmentExecute>();
            let _ = (interface.vtable().SetClientTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReferrer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckPolicy)(interface.as_raw());
            let _ = (interface.vtable().Prompt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveWithUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearClientState)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAutoComplete>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAutoComplete2>();
            let _ = (interface.vtable().SetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAutoCompleteDropDown>();
            let _ = (interface.vtable().GetDropDownStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetEnumerator)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBandHost>();
            let _ = (interface.vtable().CreateBand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBandAvailability)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyBand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBandSite>();
            let _ = (interface.vtable().AddBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumBands)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryBand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBandState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBandSiteInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandSiteInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBannerNotificationHandler>();
            let _ = (interface.vtable().OnBannerEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBanneredBar>();
            let _ = (interface.vtable().SetIconSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBitmap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBrowserFrameOptions>();
            let _ = (interface.vtable().GetFrameOptions)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBrowserService>();
            let _ = (interface.vtable().GetParentSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTitle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOleObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTravelLog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowControlWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsControlWindowShown)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IEGetDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IEParseDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisplayParseError)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NavigateToPidl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNavigateState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNavigateState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyRedirect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateWindowList)(interface.as_raw());
            let _ = (interface.vtable().UpdateBackForwardState)(interface.as_raw());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanNavigateNow)(interface.as_raw());
            let _ = (interface.vtable().GetPidl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReferrer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBrowserIndex)(interface.as_raw());
            let _ = (interface.vtable().GetBrowserByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHistoryObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHistoryObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CacheOLEServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSetCodePage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnHttpEquiv)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPalette)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterWindow)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBrowserService2>();
            let _ = (interface.vtable().WndProcBS)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAsDefFolderSettings)(interface.as_raw());
            let _ = (interface.vtable().GetViewRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnCreate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDestroy)(interface.as_raw());
            let _ = (interface.vtable().OnNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSetFocus)(interface.as_raw());
            let _ = (interface.vtable().OnFrameWindowActivateBS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseShellView)(interface.as_raw());
            let _ = (interface.vtable().ActivatePendingView)(interface.as_raw());
            let _ = (interface.vtable().CreateViewWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBrowserPropSheetExt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBaseBrowserData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutBaseBrowserData)(interface.as_raw());
            let _ = (interface.vtable().InitializeTravelLog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTopBrowser)(interface.as_raw());
            let _ = (interface.vtable().Offline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowViewResize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActivateState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateSecureLockIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDownloadManager)(interface.as_raw());
            let _ = (interface.vtable().InitializeTransitionSite)(interface.as_raw());
            let _ = (interface.vtable()._Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._CancelPendingNavigationAsync)(interface.as_raw());
            let _ = (interface.vtable()._CancelPendingView)(interface.as_raw());
            let _ = (interface.vtable()._MaySaveChanges)(interface.as_raw());
            let _ = (interface.vtable()._PauseOrResumeView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._DisableModeless)(interface.as_raw());
            let _ = (interface.vtable()._NavigateToPidl2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable()._TryShell2Rename)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._SwitchActivationNow)(interface.as_raw());
            let _ = (interface.vtable()._ExecChildren)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable()._SendChildren)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolderSetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._OnFocusChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().v_ShowHideChildWindows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._get_itbLastFocus)(interface.as_raw());
            let _ = (interface.vtable()._put_itbLastFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._UIActivateView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._GetViewBorderRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._UpdateViewRectSize)(interface.as_raw());
            let _ = (interface.vtable()._ResizeNextBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._ResizeView)(interface.as_raw());
            let _ = (interface.vtable()._GetEffectiveClientArea)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().v_GetViewStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ForwardViewMsg)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAcceleratorMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._GetToolbarCount)(interface.as_raw());
            let _ = (interface.vtable()._GetToolbarItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._SaveToolbars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._LoadToolbars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._CloseAndReleaseToolbars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().v_MayGetNextToolbarFocus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable()._ResizeNextBorderHelper)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._FindTBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._SetFocus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().v_MayTranslateAccelerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._GetBorderDWHelper)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().v_CheckZoneCrossing)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBrowserService3>();
            let _ = (interface.vtable()._PositionViewWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IEParseDisplayNameEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBrowserService4>();
            let _ = (interface.vtable().ActivateView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveViewState)(interface.as_raw());
            let _ = (interface.vtable()._ResizeAllBorders)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICDBurn>();
            let _ = (interface.vtable().GetRecorderDriveLetter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Burn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasRecordableDrive)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICDBurnExt>();
            let _ = (interface.vtable().GetSupportedActionTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICategorizer>();
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCategoryInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICategoryProvider>();
            let _ = (interface.vtable().CanCategorizeOnSCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultCategory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCategoryForSCID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategoryName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IColumnManager>();
            let _ = (interface.vtable().SetColumnInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColumnInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColumnCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColumns)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetColumns)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IColumnProvider>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommDlgBrowser>();
            let _ = (interface.vtable().OnDefaultCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnStateChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IncludeObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommDlgBrowser2>();
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultMenuText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommDlgBrowser3>();
            let _ = (interface.vtable().OnColumnClicked)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnPreViewCreated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComputerInfoChangeNotify>();
            let _ = (interface.vtable().ComputerInfoChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IConnectableCredentialProviderCredential>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICredentialProviderCredential>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnAdvise)(interface.as_raw());
            let _ = (interface.vtable().SetSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeselected)(interface.as_raw());
            let _ = (interface.vtable().GetFieldState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBitmapValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCheckboxValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubmitButtonValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetComboBoxValueCount)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetComboBoxValueAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCheckboxValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetComboBoxSelectedValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CommandLinkClicked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSerialization)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReportResult)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactManagerInterop>();
            let _ = (interface.vtable().ShowContactCardForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenu>();
            let _ = (interface.vtable().QueryContextMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommandString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenu2>();
            let _ = (interface.vtable().HandleMenuMsg)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenu3>();
            let _ = (interface.vtable().HandleMenuMsg2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenuCB>();
            let _ = (interface.vtable().CallBack)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenuSite>();
            let _ = (interface.vtable().DoContextMenuPopup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICopyHookA>();
            let _ = (interface.vtable().CopyCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICopyHookW>();
            let _ = (interface.vtable().CopyCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateProcessInputs>();
            let _ = (interface.vtable().GetCreateFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCreateFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddCreateFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHotKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStartupFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnvironmentVariable)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreatingProcess>();
            let _ = (interface.vtable().OnCreating)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProvider>();
            let _ = (interface.vtable().SetUsageScenario)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSerialization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnAdvise)(interface.as_raw());
            let _ = (interface.vtable().GetFieldDescriptorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFieldDescriptorAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCredentialCount)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCredentialAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderCredential2>();
            let _ = (interface.vtable().GetUserSid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderCredentialEvents>();
            let _ = (interface.vtable().SetFieldState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFieldInteractiveState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFieldString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFieldCheckbox)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFieldBitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFieldComboBoxSelectedItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteFieldComboBoxItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AppendFieldComboBoxItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFieldSubmitButton)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnCreatingWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderCredentialEvents2>();
            let _ = (interface.vtable().BeginFieldUpdates)(interface.as_raw());
            let _ = (interface.vtable().EndFieldUpdates)(interface.as_raw());
            let _ = (interface.vtable().SetFieldOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderCredentialWithFieldOptions>();
            let _ = (interface.vtable().GetFieldOptions)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderEvents>();
            let _ = (interface.vtable().CredentialsChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderFilter>();
            let _ = (interface.vtable().Filter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateRemoteCredential)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderSetUserArray>();
            let _ = (interface.vtable().SetUserArray)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderUser>();
            let _ = (interface.vtable().GetSid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProviderID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICredentialProviderUserArray>();
            let _ = (interface.vtable().SetProviderFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAccountOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICurrentWorkingDirectory>();
            let _ = (interface.vtable().GetDirectory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDirectory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICustomDestinationList>();
            let _ = (interface.vtable().SetAppID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AppendCategory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AppendKnownCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddUserTasks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitList)(interface.as_raw());
            let _ = (interface.vtable().GetRemovedDestinations)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortList)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDataObjectAsyncCapability>();
            let _ = (interface.vtable().SetAsyncMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAsyncMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndOperation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataObjectProvider>();
            let _ = (interface.vtable().GetDataObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataTransferManagerInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowShareUIForWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDefaultExtractIconInit>();
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNormalIcon)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOpenIcon)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetShortcutIcon)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultIcon)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDefaultFolderMenuInitialize>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMenuRestrictions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMenuRestrictions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHandlerClsid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDelegateFolder>();
            let _ = (interface.vtable().SetItemAlloc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeskBand>();
            let _ = (interface.vtable().GetBandInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDockingWindow>();
            let _ = (interface.vtable().ShowDW)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseDW)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResizeBorderDW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleWindow>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContextSensitiveHelp)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeskBand2>();
            let _ = (interface.vtable().CanRenderComposited)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompositionState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCompositionState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeskBandInfo>();
            let _ = (interface.vtable().GetDefaultBandWidth)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeskBar>();
            let _ = (interface.vtable().SetClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnPosRectChangeDB)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeskBarClient>();
            let _ = (interface.vtable().SetDeskBarSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModeDBC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UIActivateDBC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDesktopGadget>();
            let _ = (interface.vtable().RunGadget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDesktopWallpaper>();
            let _ = (interface.vtable().SetWallpaper)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWallpaper)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMonitorDevicePathAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMonitorDevicePathCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMonitorRECT)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSlideshow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSlideshow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSlideshowOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSlideshowOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AdvanceSlideshow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDestinationStreamFactory>();
            let _ = (interface.vtable().GetDestinationStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocViewSite>();
            let _ = (interface.vtable().OnSetTitle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDockingWindowFrame>();
            let _ = (interface.vtable().AddToolbar)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveToolbar)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindToolbar)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDockingWindowSite>();
            let _ = (interface.vtable().GetBorderDW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestBorderSpaceDW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBorderSpaceDW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDragSourceHelper>();
            let _ = (interface.vtable().InitializeFromBitmap)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeFromWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDragSourceHelper2>();
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDropTargetHelper>();
            let _ = (interface.vtable().DragEnter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DragLeave)(interface.as_raw());
            let _ = (interface.vtable().DragOver)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Drop)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDynamicHWHandler>();
            let _ = (interface.vtable().GetDynamicInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumACString>();
            let _ = (interface.vtable().NextItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnumOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumString>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumAssocHandlers>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumExplorerCommand>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumExtraSearch>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumFullIDList>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumHLITEM>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumIDList>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumObjects>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPublishedApps>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEnumReadyCallback>();
            let _ = (interface.vtable().EnumReady)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEnumResources>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumShellItems>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSyncMgrConflict>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSyncMgrEvents>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSyncMgrSyncItems>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTravelLogEntry>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumerableView>();
            let _ = (interface.vtable().SetEnumReadyCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEnumIDListFromContents)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExecuteCommand>();
            let _ = (interface.vtable().SetKeyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNoShowUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IExecuteCommandApplicationHostEnvironment>();
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExecuteCommandHost>();
            let _ = (interface.vtable().GetUIMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExpDispSupport>();
            let _ = (interface.vtable().FindConnectionPoint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnTranslateAccelerator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnInvoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExpDispSupportXP>();
            let _ = (interface.vtable().FindCIE4ConnectionPoint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnTranslateAccelerator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnInvoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExplorerBrowser>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Destroy)(interface.as_raw());
            let _ = (interface.vtable().SetRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPropertyBag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEmptyText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFolderSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BrowseToIDList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BrowseToObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FillFromObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAll)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentView)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExplorerBrowserEvents>();
            let _ = (interface.vtable().OnNavigationPending)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnViewCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnNavigationComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnNavigationFailed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExplorerCommand>();
            let _ = (interface.vtable().GetTitle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIcon)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetToolTip)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCanonicalName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumSubCommands)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExplorerCommandProvider>();
            let _ = (interface.vtable().GetCommands)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExplorerCommandState>();
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExplorerPaneVisibility>();
            let _ = (interface.vtable().GetPaneState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtensionServices>();
            let _ = (interface.vtable().SetAdditionalHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthenticateData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtractIconA>();
            let _ = (interface.vtable().GetIconLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Extract)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtractIconW>();
            let _ = (interface.vtable().GetIconLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Extract)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtractImage>();
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Extract)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtractImage2>();
            let _ = (interface.vtable().GetDateStamp)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileDialog>();
            let _ = (interface.vtable().SetFileTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFileTypeIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileTypeIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOkButtonLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileNameLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPlace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearClientData)(interface.as_raw());
            let _ = (interface.vtable().SetFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IModalWindow>();
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileDialog2>();
            let _ = (interface.vtable().SetCancelButtonLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNavigationRoot)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileDialogControlEvents>();
            let _ = (interface.vtable().OnItemSelected)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnButtonClicked)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnCheckButtonToggled)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnControlActivating)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileDialogCustomize>();
            let _ = (interface.vtable().EnableOpenDropDown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddMenu)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPushButton)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddComboBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddRadioButtonList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddCheckButton)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEditBox)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSeparator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetControlLabel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControlState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetControlState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEditBoxText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEditBoxText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCheckButtonState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCheckButtonState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddControlItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveControlItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllControlItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetControlItemState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetControlItemState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelectedControlItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSelectedControlItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartVisualGroup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndVisualGroup)(interface.as_raw());
            let _ = (interface.vtable().MakeProminent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetControlItemText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileDialogEvents>();
            let _ = (interface.vtable().OnFileOk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnFolderChanging)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnFolderChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSelectionChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnShareViolation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnTypeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnOverwrite)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileIsInUse>();
            let _ = (interface.vtable().GetAppName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUsage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSwitchToHWND)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseFile)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFileOpenDialog>();
            let _ = (interface.vtable().GetResults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectedItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileOperation>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOperationFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgressMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgressDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwnerWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyPropertiesToItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyPropertiesToItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenameItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenameItems)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveItems)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyItems)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NewItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PerformOperations)(interface.as_raw());
            let _ = (interface.vtable().GetAnyOperationsAborted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileOperation2>();
            let _ = (interface.vtable().SetOperationFlags2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileOperationProgressSink>();
            let _ = (interface.vtable().StartOperations)(interface.as_raw());
            let _ = (interface.vtable().FinishOperations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreRenameItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostRenameItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreMoveItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostMoveItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreCopyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostCopyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreDeleteItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostDeleteItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreNewItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostNewItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateProgress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetTimer)(interface.as_raw());
            let _ = (interface.vtable().PauseTimer)(interface.as_raw());
            let _ = (interface.vtable().ResumeTimer)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFileSaveDialog>();
            let _ = (interface.vtable().SetSaveAsItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCollectedProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSearchBand>();
            let _ = (interface.vtable().SetFocus)(interface.as_raw());
            let _ = (interface.vtable().SetSearchParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryFile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSyncMergeHandler>();
            let _ = (interface.vtable().Merge)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowResolveConflictUIAsync)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSystemBindData>();
            let _ = (interface.vtable().SetFindData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFindData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSystemBindData2>();
            let _ = (interface.vtable().SetFileID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJunctionCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJunctionCLSID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderBandPriv>();
            let _ = (interface.vtable().SetCascade)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccelerators)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNoIcons)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNoText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderFilter>();
            let _ = (interface.vtable().ShouldShow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnumFlags)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderFilterSite>();
            let _ = (interface.vtable().SetFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderView>();
            let _ = (interface.vtable().GetCurrentViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Items)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelectionMarkedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFocusedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAutoArrange)(interface.as_raw());
            let _ = (interface.vtable().SelectItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectAndPositionItems)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderView2>();
            let _ = (interface.vtable().SetGroupBy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGroupBy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetViewProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTileViewProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExtendedTileViewProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentFolderFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentFolderFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSortColumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSortColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSortColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVisibleItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelectedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelectionState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeVerbOnSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetViewModeAndIconSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewModeAndIconSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGroupSubsetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGroupSubsetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMoveInSameFolder)(interface.as_raw());
            let _ = (interface.vtable().DoRename)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFolderViewHost>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderViewOC>();
            let _ = (interface.vtable().SetFolderView)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderViewOptions>();
            let _ = (interface.vtable().SetFolderViewOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolderViewOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderViewSettings>();
            let _ = (interface.vtable().GetColumnPropertyList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGroupByProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolderFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSortColumns)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGroupSubsetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFrameworkInputPane>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AdviseWithHWND)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Location)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFrameworkInputPaneHandler>();
            let _ = (interface.vtable().Showing)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Hiding)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetServiceIds>();
            let _ = (interface.vtable().GetServiceIds)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHWEventHandler>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HandleEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HandleEventWithContent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHWEventHandler2>();
            let _ = (interface.vtable().HandleEventWithHWND)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHandlerActivationHost>();
            let _ = (interface.vtable().BeforeCoCreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeforeCreateProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHandlerInfo>();
            let _ = (interface.vtable().GetApplicationDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationPublisher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationIconReference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHandlerInfo2>();
            let _ = (interface.vtable().GetApplicationId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHlink>();
            let _ = (interface.vtable().SetHlinkSite)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHlinkSite)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMonikerReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMonikerReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStringReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTargetFrameName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetFrameName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMiscStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAdditionalParams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAdditionalParams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHlinkBrowseContext>();
            let _ = (interface.vtable().Register)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Revoke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBrowseWindowInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBrowseWindowInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialHlink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnNavigateHlink)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateHlink)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumNavigationStack)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryHlink)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHlink)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentHlink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHlinkFrame>();
            let _ = (interface.vtable().SetBrowseContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBrowseContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnNavigate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateHlink)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHlinkSite>();
            let _ = (interface.vtable().QueryService)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMoniker)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadyToNavigate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnNavigationComplete)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHlinkTarget>();
            let _ = (interface.vtable().SetBrowseContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBrowseContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMoniker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHomeGroup>();
            let _ = (interface.vtable().IsMember)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowSharingWizard)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIOCancelInformation>();
            let _ = (interface.vtable().SetCancelInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCancelInformation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IImageRecompress>();
            let _ = (interface.vtable().RecompressImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeCommand>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeNetworkFolder>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeObject>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInitializeWithBindCtx>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeWithItem>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeWithPropertyStore>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeWithWindow>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInputObject>();
            let _ = (interface.vtable().UIActivateIO)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasFocusIO)(interface.as_raw());
            let _ = (interface.vtable().TranslateAcceleratorIO)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInputObject2>();
            let _ = (interface.vtable().TranslateAcceleratorGlobal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInputObjectSite>();
            let _ = (interface.vtable().OnFocusChangeIS)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInputPaneAnimationCoordinator>();
            let _ = (interface.vtable().AddAnimation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInputPanelConfiguration>();
            let _ = (interface.vtable().EnableFocusTracking)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInputPanelInvocationConfiguration>();
            let _ = (interface.vtable().RequireTouchInEditControl)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInsertItem>();
            let _ = (interface.vtable().InsertItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IItemNameLimits>();
            let _ = (interface.vtable().GetValidCharacters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMaxLength)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKnownFolder>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShellItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRedirectionCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolderDefinition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKnownFolderManager>();
            let _ = (interface.vtable().FolderIdFromCsidl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FolderIdToCsidl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolderIds)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolderByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFolderFromPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindFolderFromIDList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Redirect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILaunchSourceAppUserModelId>();
            let _ = (interface.vtable().GetAppUserModelId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILaunchSourceViewSizePreference>();
            let _ = (interface.vtable().GetSourceViewToPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceViewSizePreference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILaunchTargetMonitor>();
            let _ = (interface.vtable().GetMonitor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILaunchTargetViewSizePreference>();
            let _ = (interface.vtable().GetTargetViewSizePreference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILaunchUIContext>();
            let _ = (interface.vtable().SetAssociatedWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTabGroupingPreference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILaunchUIContextProvider>();
            let _ = (interface.vtable().UpdateContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMenuBand>();
            let _ = (interface.vtable().IsMenuMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateMenuMessage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMenuPopup>();
            let _ = (interface.vtable().Popup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubMenu)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INameSpaceTreeAccessible>();
            let _ = (interface.vtable().OnGetDefaultAccessibilityAction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDoDefaultAccessibilityAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnGetAccessibilityRole)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INameSpaceTreeControl>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TreeAdvise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TreeUnadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendRoot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertRoot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllRoots)(interface.as_raw());
            let _ = (interface.vtable().GetRootItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetItemState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelectedItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemCustomState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetItemCustomState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnsureItemVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTheme)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HitTest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CollapseAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INameSpaceTreeControl2>();
            let _ = (interface.vtable().SetControlStyle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControlStyle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetControlStyle2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControlStyle2)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INameSpaceTreeControlCustomDraw>();
            let _ = (interface.vtable().PrePaint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostPaint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemPrePaint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemPostPaint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INameSpaceTreeControlDropHandler>();
            let _ = (interface.vtable().OnDragEnter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDragOver)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDragPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDrop)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDropPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDragLeave)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INameSpaceTreeControlEvents>();
            let _ = (interface.vtable().OnItemClick)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnPropertyItemCommit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnItemStateChanging)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnItemStateChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnSelectionChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnKeyboardInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnBeforeExpand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAfterExpand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnBeginLabelEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnEndLabelEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnGetToolTip)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnBeforeItemDelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnItemAdded)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnItemDeleted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnBeforeContextMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnAfterContextMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnBeforeStateImageChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnGetDefaultIconIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INameSpaceTreeControlFolderCapabilities>();
            let _ = (interface.vtable().GetFolderCapabilities)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INamedPropertyBag>();
            let _ = (interface.vtable().ReadPropertyNPB)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePropertyNPB)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemovePropertyNPB)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INamespaceWalk>();
            let _ = (interface.vtable().Walk)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDArrayResult)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INamespaceWalkCB>();
            let _ = (interface.vtable().FoundItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnterFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LeaveFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeProgressDialog)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INamespaceWalkCB2>();
            let _ = (interface.vtable().WalkComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkFolderInternal>();
            let _ = (interface.vtable().GetResourceDisplayType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INewMenuClient>();
            let _ = (interface.vtable().IncludeItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectAndEditItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INewShortcutHookA>();
            let _ = (interface.vtable().SetReferent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReferent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtension)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INewShortcutHookW>();
            let _ = (interface.vtable().SetReferent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReferent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtension)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INewWDEvents>();
            let _ = (interface.vtable().PassportAuthenticate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebWizardHost>();
            let _ = (interface.vtable().FinalBack)(interface.as_raw());
            let _ = (interface.vtable().FinalNext)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().SetCaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Caption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_Property)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Property)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWizardButtons)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHeaderText)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INewWindowManager>();
            let _ = (interface.vtable().EvaluateNewWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INotifyReplica>();
            let _ = (interface.vtable().YouAreAReplica)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjMgr>();
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectProvider>();
            let _ = (interface.vtable().QueryObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWithAppUserModelID>();
            let _ = (interface.vtable().SetAppID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAppID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWithBackReferences>();
            let _ = (interface.vtable().RemoveBackReferences)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IObjectWithCancelEvent>();
            let _ = (interface.vtable().GetCancelEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWithFolderEnumMode>();
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWithProgID>();
            let _ = (interface.vtable().SetProgID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProgID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWithSelection>();
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenControlPanel>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentView)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenSearchSource>();
            let _ = (interface.vtable().GetResults)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOperationsProgressDialog>();
            let _ = (interface.vtable().StartProgressDialog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopProgressDialog)(interface.as_raw());
            let _ = (interface.vtable().SetOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateLocations)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetTimer)(interface.as_raw());
            let _ = (interface.vtable().PauseTimer)(interface.as_raw());
            let _ = (interface.vtable().ResumeTimer)(interface.as_raw());
            let _ = (interface.vtable().GetMilliseconds)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOperationStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPackageDebugSettings>();
            let _ = (interface.vtable().EnableDebugging)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisableDebugging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Suspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminateAllProcesses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetSessionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateBackgroundTasks)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateBackgroundTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartServicing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopServicing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSessionRedirection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopSessionRedirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageExecutionState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForPackageStateChanges)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterForPackageStateChanges)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPackageDebugSettings2>();
            let _ = (interface.vtable().EnumerateApps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPackageExecutionStateChangeNotification>();
            let _ = (interface.vtable().OnStateChanged)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IParentAndItem>();
            let _ = (interface.vtable().SetParentAndItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParentAndItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IParseAndCreateItem>();
            let _ = (interface.vtable().SetItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistFolder>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistFolder2>();
            let _ = (interface.vtable().GetCurFolder)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistFolder3>();
            let _ = (interface.vtable().InitializeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolderTargetInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistIDList>();
            let _ = (interface.vtable().SetIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIDList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPreviewHandler>();
            let _ = (interface.vtable().SetWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoPreview)(interface.as_raw());
            let _ = (interface.vtable().Unload)(interface.as_raw());
            let _ = (interface.vtable().SetFocus)(interface.as_raw());
            let _ = (interface.vtable().QueryFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPreviewHandlerFrame>();
            let _ = (interface.vtable().GetWindowContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPreviewHandlerVisuals>();
            let _ = (interface.vtable().SetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTextColor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPreviousVersionsInfo>();
            let _ = (interface.vtable().AreSnapshotsAvailable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProfferService>();
            let _ = (interface.vtable().ProfferService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RevokeService)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProgressDialog>();
            let _ = (interface.vtable().StartProgressDialog)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StopProgressDialog)(interface.as_raw());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAnimation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasUserCancelled)(interface.as_raw());
            let _ = (interface.vtable().SetProgress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProgress64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLine)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCancelMsg)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Timer)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyKeyStore>();
            let _ = (interface.vtable().GetKeyCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AppendKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKeyInStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPublishedApp>();
            let _ = (interface.vtable().Install)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPublishedAppInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unschedule)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellApp>();
            let _ = (interface.vtable().GetAppInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleActions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSlowAppInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedSlowAppInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInstalled)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPublishedApp2>();
            let _ = (interface.vtable().Install2)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPublishingWizard>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransferManifest)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWizardExtension>();
            let _ = (interface.vtable().AddPages)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFirstPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastPage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryAssociations>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnum)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryCancelAutoPlay>();
            let _ = (interface.vtable().AllowAutoPlay)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryCodePage>();
            let _ = (interface.vtable().GetCodePage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodePage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryContinue>();
            let _ = (interface.vtable().QueryContinue)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IQueryContinueWithStatus>();
            let _ = (interface.vtable().SetStatusMessage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryInfo>();
            let _ = (interface.vtable().GetInfoTip)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInfoFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRegTreeItem>();
            let _ = (interface.vtable().GetCheckState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCheckState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRelatedItem>();
            let _ = (interface.vtable().GetItemIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteComputer>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IResolveShellLink>();
            let _ = (interface.vtable().ResolveShellLink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IResultsFolder>();
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddIDList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRunnableTask>();
            let _ = (interface.vtable().Run)(interface.as_raw());
            let _ = (interface.vtable().Kill)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Suspend)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().IsRunning)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IScriptErrorList>();
            let _ = (interface.vtable().advanceError)(interface.as_raw());
            let _ = (interface.vtable().retreatError)(interface.as_raw());
            let _ = (interface.vtable().canAdvanceError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().canRetreatError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getErrorLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getErrorChar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getErrorMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getErrorUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAlwaysShowLockState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getDetailsPaneOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setDetailsPaneOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getPerErrorDisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setPerErrorDisplay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchBoxInfo>();
            let _ = (interface.vtable().GetCondition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchContext>();
            let _ = (interface.vtable().GetSearchUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSearchText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSearchStyle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchFolderItemFactory>();
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFolderTypeID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFolderLogicalViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIconSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisibleColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSortColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGroupColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStacks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCondition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShellItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISharedBitmap>();
            let _ = (interface.vtable().GetSharedBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeBitmap)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Detach)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISharingConfigurationManager>();
            let _ = (interface.vtable().CreateShare)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteShare)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShareExists)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSharePermissions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SharePrinters)(interface.as_raw());
            let _ = (interface.vtable().StopSharingPrinters)(interface.as_raw());
            let _ = (interface.vtable().ArePrintersShared)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellBrowser>();
            let _ = (interface.vtable().InsertMenusSB)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMenuSB)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveMenusSB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatusTextSB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableModelessSB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateAcceleratorSB)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BrowseObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewStateStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControlWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendControlMsg)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryActiveShellView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnViewWindowActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetToolbarItems)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellChangeNotify>();
            let _ = (interface.vtable().OnChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellDetails>();
            let _ = (interface.vtable().GetDetailsOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ColumnClick)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellDispatch>();
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NameSpace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BrowseForFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Windows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Explore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinimizeAll)(interface.as_raw());
            let _ = (interface.vtable().UndoMinimizeALL)(interface.as_raw());
            let _ = (interface.vtable().FileRun)(interface.as_raw());
            let _ = (interface.vtable().CascadeWindows)(interface.as_raw());
            let _ = (interface.vtable().TileVertically)(interface.as_raw());
            let _ = (interface.vtable().TileHorizontally)(interface.as_raw());
            let _ = (interface.vtable().ShutdownWindows)(interface.as_raw());
            let _ = (interface.vtable().Suspend)(interface.as_raw());
            let _ = (interface.vtable().EjectPC)(interface.as_raw());
            let _ = (interface.vtable().SetTime)(interface.as_raw());
            let _ = (interface.vtable().TrayProperties)(interface.as_raw());
            let _ = (interface.vtable().Help)(interface.as_raw());
            let _ = (interface.vtable().FindFiles)(interface.as_raw());
            let _ = (interface.vtable().FindComputer)(interface.as_raw());
            let _ = (interface.vtable().RefreshMenu)(interface.as_raw());
            let _ = (interface.vtable().ControlPanelItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellDispatch2>();
            let _ = (interface.vtable().IsRestricted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShellExecute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindPrinter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ServiceStart)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ServiceStop)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsServiceRunning)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CanStartStopService)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowBrowserBar)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellDispatch3>();
            let _ = (interface.vtable().AddToRecent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellDispatch4>();
            let _ = (interface.vtable().WindowsSecurity)(interface.as_raw());
            let _ = (interface.vtable().ToggleDesktop)(interface.as_raw());
            let _ = (interface.vtable().ExplorerPolicy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSetting)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellDispatch5>();
            let _ = (interface.vtable().WindowSwitcher)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellDispatch6>();
            let _ = (interface.vtable().SearchCommand)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellExtInit>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFavoritesNameSpace>();
            let _ = (interface.vtable().MoveSelectionUp)(interface.as_raw());
            let _ = (interface.vtable().MoveSelectionDown)(interface.as_raw());
            let _ = (interface.vtable().ResetSort)(interface.as_raw());
            let _ = (interface.vtable().NewFolder)(interface.as_raw());
            let _ = (interface.vtable().Synchronize)(interface.as_raw());
            let _ = (interface.vtable().Import)(interface.as_raw());
            let _ = (interface.vtable().Export)(interface.as_raw());
            let _ = (interface.vtable().InvokeContextMenuCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveSelectionTo)(interface.as_raw());
            let _ = (interface.vtable().SubscriptionsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSubscriptionForSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteSubscriptionForSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRoot)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolder>();
            let _ = (interface.vtable().ParseDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindToObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindToStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateViewObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributesOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUIObjectOf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisplayNameOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNameOf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolder2>();
            let _ = (interface.vtable().GetDefaultSearchGUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumSearches)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultColumn)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultColumnState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDetailsEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDetailsOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MapColumnToSCID)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolderBand>();
            let _ = (interface.vtable().InitializeSFB)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBandInfoSFB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandInfoSFB)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolderView>();
            let _ = (interface.vtable().Rearrange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArrangeParam)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArrangeGrid)(interface.as_raw());
            let _ = (interface.vtable().AutoArrange)(interface.as_raw());
            let _ = (interface.vtable().GetAutoArrange)(interface.as_raw());
            let _ = (interface.vtable().AddObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjectCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RefreshObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectedCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectedObjects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDropOnSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDragPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDropPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveIcons)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetItemPos)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsBkDropTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClipboard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Select)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuerySupport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutomationObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolderViewCB>();
            let _ = (interface.vtable().MessageSFVCB)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolderViewDual>();
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Folder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectedItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FocusedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PopupItemMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Script)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ViewOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolderViewDual2>();
            let _ = (interface.vtable().CurrentViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectItemRelative)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellFolderViewDual3>();
            let _ = (interface.vtable().GroupBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FolderFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFolderFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SortColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSortColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIconSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IconSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilterView)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellIcon>();
            let _ = (interface.vtable().GetIconOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellIconOverlay>();
            let _ = (interface.vtable().GetOverlayIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOverlayIconIndex)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellIconOverlayIdentifier>();
            let _ = (interface.vtable().IsMemberOf)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOverlayInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellIconOverlayManager>();
            let _ = (interface.vtable().GetFileOverlayInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReservedOverlayInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RefreshOverlayImages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadNonloadedOverlayIdentifiers)(interface.as_raw());
            let _ = (interface.vtable().OverlayIndexFromImageIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellImageData>();
            let _ = (interface.vtable().Decode)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NextFrame)(interface.as_raw());
            let _ = (interface.vtable().NextPage)(interface.as_raw());
            let _ = (interface.vtable().PrevPage)(interface.as_raw());
            let _ = (interface.vtable().IsTransparent)(interface.as_raw());
            let _ = (interface.vtable().IsAnimated)(interface.as_raw());
            let _ = (interface.vtable().IsVector)(interface.as_raw());
            let _ = (interface.vtable().IsMultipage)(interface.as_raw());
            let _ = (interface.vtable().IsEditable)(interface.as_raw());
            let _ = (interface.vtable().IsPrintable)(interface.as_raw());
            let _ = (interface.vtable().IsDecoded)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawDataFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPixelFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Rotate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scale)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DiscardEdit)(interface.as_raw());
            let _ = (interface.vtable().SetEncoderParams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResolution)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEncoderParams)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterAbort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloneFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReplaceFrame)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellImageDataAbort>();
            let _ = (interface.vtable().QueryAbort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellImageDataFactory>();
            let _ = (interface.vtable().CreateIShellImageData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateImageFromFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateImageFromStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDataFormatFromPath)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellItem>();
            let _ = (interface.vtable().BindToHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellItem2>();
            let _ = (interface.vtable().GetPropertyStore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyStoreWithCreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyStoreForKeys)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyDescriptionList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCLSID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFileTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInt32)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUInt32)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUInt64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBool)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellItemArray>();
            let _ = (interface.vtable().BindToHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyStore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyDescriptionList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellItemFilter>();
            let _ = (interface.vtable().IncludeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumFlagsForItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellItemImageFactory>();
            let _ = (interface.vtable().GetImage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellItemResources>();
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTimes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResourceDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumResources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportsResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenResource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateResource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MarkForDelete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellLibrary>();
            let _ = (interface.vtable().LoadLibraryFromItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadLibraryFromKnownFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolders)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultSaveFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultSaveFolder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFolderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFolderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveInKnownFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellLinkA>();
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWorkingDirectory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArguments)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHotkey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHotkey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShowCmd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowCmd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIconLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRelativePath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellLinkDataList>();
            let _ = (interface.vtable().AddDataBlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyDataBlock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveDataBlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellLinkDual>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Arguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hotkey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHotkey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIconLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellLinkDual2>();
            let _ = (interface.vtable().Target)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellLinkW>();
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIDList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWorkingDirectory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArguments)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHotkey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHotkey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShowCmd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowCmd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIconLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRelativePath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellMenu>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMenuInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetShellFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetShellFolder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvalidateItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMenuToolbar)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellMenuCallback>();
            let _ = (interface.vtable().CallbackSM)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellNameSpace>();
            let _ = (interface.vtable().EnumOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnumOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Root)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Depth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Mode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTVFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TVFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Columns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountViewTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetViewType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectedItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Expand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnselectAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellPropSheetExt>();
            let _ = (interface.vtable().AddPages)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReplacePage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellRunDll>();
            let _ = (interface.vtable().Run)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellService>();
            let _ = (interface.vtable().SetOwner)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellTaskScheduler>();
            let _ = (interface.vtable().AddTask)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTasks)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CountTasks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellUIHelper>();
            let _ = (interface.vtable().ResetFirstBootMode)(interface.as_raw());
            let _ = (interface.vtable().ResetSafeMode)(interface.as_raw());
            let _ = (interface.vtable().RefreshOfflineDesktop)(interface.as_raw());
            let _ = (interface.vtable().AddFavorite)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDesktopComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSubscribed)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NavigateAndFind)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ImportExportFavorites)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AutoCompleteSaveForm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoScan)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AutoCompleteAttach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowBrowserUI)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellUIHelper2>();
            let _ = (interface.vtable().AddSearchProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunOnceShown)(interface.as_raw());
            let _ = (interface.vtable().SkipRunOnce)(interface.as_raw());
            let _ = (interface.vtable().CustomizeSettings)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SqmEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PhishingEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BrandImageUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SkipTabsWelcome)(interface.as_raw());
            let _ = (interface.vtable().DiagnoseConnection)(interface.as_raw());
            let _ = (interface.vtable().CustomizeClearType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSearchProviderInstalled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSearchMigrated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultSearchProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunOnceRequiredSettingsComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunOnceHasShown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchGuideUrl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellUIHelper3>();
            let _ = (interface.vtable().AddService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsServiceInstalled)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InPrivateFilteringEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddToFavoritesBar)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BuildNewTabPage)(interface.as_raw());
            let _ = (interface.vtable().SetRecentlyClosedVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActivitiesVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContentDiscoveryReset)(interface.as_raw());
            let _ = (interface.vtable().IsSuggestedSitesEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableSuggestedSites)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NavigateToSuggestedSites)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowTabsHelp)(interface.as_raw());
            let _ = (interface.vtable().ShowInPrivateHelp)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellUIHelper4>();
            let _ = (interface.vtable().msIsSiteMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msSiteModeShowThumbBar)(interface.as_raw());
            let _ = (interface.vtable().msSiteModeAddThumbBarButton)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msSiteModeUpdateThumbBarButton)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msSiteModeSetIconOverlay)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().msSiteModeClearIconOverlay)(interface.as_raw());
            let _ = (interface.vtable().msAddSiteMode)(interface.as_raw());
            let _ = (interface.vtable().msSiteModeCreateJumpList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msSiteModeAddJumpListItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msSiteModeClearJumpList)(interface.as_raw());
            let _ = (interface.vtable().msSiteModeShowJumpList)(interface.as_raw());
            let _ = (interface.vtable().msSiteModeAddButtonStyle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msSiteModeShowButtonStyle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().msSiteModeActivate)(interface.as_raw());
            let _ = (interface.vtable().msIsSiteModeFirstRun)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().msAddTrackingProtectionList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().msTrackingProtectionEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msActiveXFilteringEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellUIHelper5>();
            let _ = (interface.vtable().msProvisionNetworks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().msReportSafeUrl)(interface.as_raw());
            let _ = (interface.vtable().msSiteModeRefreshBadge)(interface.as_raw());
            let _ = (interface.vtable().msSiteModeClearBadge)(interface.as_raw());
            let _ = (interface.vtable().msDiagnoseConnectionUILess)(interface.as_raw());
            let _ = (interface.vtable().msLaunchNetworkClientHelp)(interface.as_raw());
            let _ = (interface.vtable().msChangeDefaultBrowser)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellUIHelper6>();
            let _ = (interface.vtable().msStopPeriodicTileUpdate)(interface.as_raw());
            let _ = (interface.vtable().msStartPeriodicTileUpdate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msStartPeriodicTileUpdateBatch)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msClearTile)(interface.as_raw());
            let _ = (interface.vtable().msEnableTileNotificationQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msPinnedSiteState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msEnableTileNotificationQueueForSquare150x150)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msEnableTileNotificationQueueForWide310x150)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msEnableTileNotificationQueueForSquare310x310)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScheduledTileNotification)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msRemoveScheduledTileNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msStartPeriodicBadgeUpdate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().msStopPeriodicBadgeUpdate)(interface.as_raw());
            let _ = (interface.vtable().msLaunchInternetOptions)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IShellUIHelper7>();
            let _ = (interface.vtable().SetExperimentalFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExperimentalFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExperimentalValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExperimentalValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetAllExperimentalFlagsAndValues)(interface.as_raw());
            let _ = (interface.vtable().GetNeedIEAutoLaunchFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNeedIEAutoLaunchFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasNeedIEAutoLaunchFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LaunchIE)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellUIHelper8>();
            let _ = (interface.vtable().GetCVListData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCVListLocalData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEMIEListData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEMIEListLocalData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenFavoritesPane)(interface.as_raw());
            let _ = (interface.vtable().OpenFavoritesSettings)(interface.as_raw());
            let _ = (interface.vtable().LaunchInHVSI)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellUIHelper9>();
            let _ = (interface.vtable().GetOSSku)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellView>();
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableModeless)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UIActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().CreateViewWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyViewWindow)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPropertySheetPages)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveViewState)(interface.as_raw());
            let _ = (interface.vtable().SelectItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellView2>();
            let _ = (interface.vtable().GetView)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateViewWindow2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HandleRename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectAndPositionItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellView3>();
            let _ = (interface.vtable().CreateViewWindow3)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IShellWindows>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Register)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterPending)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Revoke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnNavigate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnActivated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindWindowSW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnCreated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessAttachDetach)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISortColumnArray>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSortType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStartMenuPinnedList>();
            let _ = (interface.vtable().RemoveFromList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStorageProviderBanners>();
            let _ = (interface.vtable().SetBanner)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearBanner)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearAllBanners)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBanner)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStorageProviderCopyHook>();
            let _ = (interface.vtable().CopyCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStorageProviderHandler>();
            let _ = (interface.vtable().GetPropertyHandlerFromPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyHandlerFromUri)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyHandlerFromFileId)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStorageProviderPropertyHandler>();
            let _ = (interface.vtable().RetrieveProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamAsync>();
            let _ = (interface.vtable().ReadAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OverlappedResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelIo)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IStream>();
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().LockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISequentialStream>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamUnbufferedInfo>();
            let _ = (interface.vtable().GetSectorSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISuspensionDependencyManager>();
            let _ = (interface.vtable().RegisterAsChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GroupChildWithParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UngroupChildFromParent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrConflict>();
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConflictIdInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemsArray)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResolutionHandler)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrConflictFolder>();
            let _ = (interface.vtable().GetConflictIDList)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrConflictItems>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrConflictPresenter>();
            let _ = (interface.vtable().PresentConflict)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrConflictResolutionItems>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrConflictResolveInfo>();
            let _ = (interface.vtable().GetIterationInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPresenterNextStep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPresenterChoice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemChoiceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemChoice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPresenterNextStep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPresenterChoice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetItemChoices)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrConflictStore>();
            let _ = (interface.vtable().EnumConflicts)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindToConflict)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveConflicts)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrControl>();
            let _ = (interface.vtable().StartHandlerSync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StartItemSync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StartSyncAll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopHandlerSync)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopItemSync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StopSyncAll)(interface.as_raw());
            let _ = (interface.vtable().UpdateHandlerCollection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateHandler)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateEvents)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateConflict)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateConflicts)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrEnumItems>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrEvent>();
            let _ = (interface.vtable().GetEventID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHandlerID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLinkText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLinkReference)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrEventLinkUIOperation>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrUIOperation>();
            let _ = (interface.vtable().Run)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrEventStore>();
            let _ = (interface.vtable().GetEventEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrHandler>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHandlerInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolicies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Synchronize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrHandlerCollection>();
            let _ = (interface.vtable().GetHandlerEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindToHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrHandlerInfo>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastSyncTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsActive)(interface.as_raw());
            let _ = (interface.vtable().IsEnabled)(interface.as_raw());
            let _ = (interface.vtable().IsConnected)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISyncMgrRegister>();
            let _ = (interface.vtable().RegisterSyncMgrHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterSyncMgrHandler)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHandlerRegistrationInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrResolutionHandler>();
            let _ = (interface.vtable().QueryAbilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeepOther)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KeepRecent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFromSyncSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeepItems)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrScheduleWizardUIOperation>();
            let _ = (interface.vtable().InitWizard)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrSessionCreator>();
            let _ = (interface.vtable().CreateSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrSyncCallback>();
            let _ = (interface.vtable().ReportProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHandlerProgressText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReportEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CanContinue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryForAdditionalItems)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddItemToSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddIUnknownToSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProposeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportManualSync)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISyncMgrSyncItem>();
            let _ = (interface.vtable().GetItemID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolicies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISyncMgrSyncItemContainer>();
            let _ = (interface.vtable().GetSyncItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSyncItemEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSyncItemCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrSyncItemInfo>();
            let _ = (interface.vtable().GetTypeLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastSyncTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEnabled)(interface.as_raw());
            let _ = (interface.vtable().IsConnected)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISyncMgrSyncResult>();
            let _ = (interface.vtable().Result)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrSynchronize>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHandlerInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumSyncMgrItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProgressCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrepareForSync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Synchronize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetItemStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrSynchronizeCallback>();
            let _ = (interface.vtable().ShowPropertiesCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrepareForSyncCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SynchronizeCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowErrorCompleted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableModeless)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Progress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LogError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteLogError)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EstablishConnection)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncMgrSynchronizeInvoke>();
            let _ = (interface.vtable().UpdateItems)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITaskbarList>();
            let _ = (interface.vtable().HrInit)(interface.as_raw());
            let _ = (interface.vtable().AddTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivateTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActiveAlt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskbarList2>();
            let _ = (interface.vtable().MarkFullscreenWindow)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskbarList3>();
            let _ = (interface.vtable().SetProgressValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProgressState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterTab)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTabOrder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTabActive)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ThumbBarAddButtons)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ThumbBarUpdateButtons)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ThumbBarSetImageList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOverlayIcon)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThumbnailTooltip)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThumbnailClip)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskbarList4>();
            let _ = (interface.vtable().SetTabProperties)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailCache>();
            let _ = (interface.vtable().GetThumbnail)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThumbnailByID)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailCachePrimer>();
            let _ = (interface.vtable().PageInThumbnail)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailCapture>();
            let _ = (interface.vtable().CaptureThumbnail)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailHandlerFactory>();
            let _ = (interface.vtable().GetThumbnailHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailProvider>();
            let _ = (interface.vtable().GetThumbnail)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailSettings>();
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailStreamCache>();
            let _ = (interface.vtable().GetThumbnailStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThumbnailStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITrackShellMenu>();
            let _ = (interface.vtable().SetObscured)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Popup)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITranscodeImage>();
            let _ = (interface.vtable().TranscodeImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransferAdviseSink>();
            let _ = (interface.vtable().UpdateProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateTransferState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConfirmOverwrite)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfirmEncryptionLoss)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileFailure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SubStreamFailure)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PropertyFailure)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransferDestination>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransferSource>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RecycleItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RenameItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LinkItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplyPropertiesToItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultDestinationName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnterFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LeaveFolder)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITravelEntry>();
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPidl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITravelLog>();
            let _ = (interface.vtable().AddEntry)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateEntry)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateExternal)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Travel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTravelEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindTravelEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetToolTipText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertMenuEntries)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountEntries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITravelLogClient>();
            let _ = (interface.vtable().FindWindowByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindowData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadHistoryPosition)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITravelLogEntry>();
            let _ = (interface.vtable().GetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetURL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITravelLogStg>();
            let _ = (interface.vtable().CreateEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TravelTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumEntries)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindEntries)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEntry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRelativeEntry)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITrayDeskBand>();
            let _ = (interface.vtable().ShowDeskBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HideDeskBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDeskBandShown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeskBandRegistrationChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IURLSearchHook>();
            let _ = (interface.vtable().Translate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IURLSearchHook2>();
            let _ = (interface.vtable().TranslateWithSearchContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUniformResourceLocatorA>();
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeCommand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUniformResourceLocatorW>();
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeCommand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateIDList>();
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserAccountChangeCallback>();
            let _ = (interface.vtable().OnPictureChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserNotification>();
            let _ = (interface.vtable().SetBalloonInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBalloonRetry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIconInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlaySound)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserNotification2>();
            let _ = (interface.vtable().SetBalloonInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBalloonRetry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIconInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlaySound)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserNotificationCallback>();
            let _ = (interface.vtable().OnBalloonUserClick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnLeftClick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnContextMenu)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVirtualDesktopManager>();
            let _ = (interface.vtable().IsWindowOnCurrentVirtualDesktop)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindowDesktopId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveWindowToDesktop)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVisualProperties>();
            let _ = (interface.vtable().SetWatermark)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetColor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetItemHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFont)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTheme)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebBrowser>();
            let _ = (interface.vtable().GoBack)(interface.as_raw());
            let _ = (interface.vtable().GoForward)(interface.as_raw());
            let _ = (interface.vtable().GoHome)(interface.as_raw());
            let _ = (interface.vtable().GoSearch)(interface.as_raw());
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Refresh2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Container)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TopLevelContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocationURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Busy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebBrowser2>();
            let _ = (interface.vtable().Navigate2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryStatusWB)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecWB)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowBrowserBar)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Offline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Silent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSilent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterAsBrowser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRegisterAsBrowser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterAsDropTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRegisterAsDropTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TheaterMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTheaterMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddressBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAddressBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resizable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetResizable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebBrowserApp>();
            let _ = (interface.vtable().Quit)(interface.as_raw());
            let _ = (interface.vtable().ClientToWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PutProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HWND)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FullName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Visible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatusBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ToolBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetToolBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MenuBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMenuBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFullScreen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebWizardExtension>();
            let _ = (interface.vtable().SetInitialURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetErrorURL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebWizardHost2>();
            let _ = (interface.vtable().SignString)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWizardSite>();
            let _ = (interface.vtable().GetPreviousPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCancelledPage)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1948,
        "every cataloged Windows.Win32.UI.Shell COM method and required base vtable slot was dispatched"
    );
}
