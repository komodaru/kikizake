#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::MediaPlayer::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IFeed,
    IDispatch,
    IFeed2,
    IFeedEnclosure,
    IFeedEvents,
    IFeedFolder,
    IFeedFolderEvents,
    IFeedItem,
    IFeedItem2,
    IFeedsEnum,
    IFeedsManager,
    IWMPAudioRenderConfig,
    IWMPCdrom,
    IWMPCdromBurn,
    IWMPCdromCollection,
    IWMPCdromRip,
    IWMPClosedCaption,
    IWMPClosedCaption2,
    IWMPContentContainer,
    IWMPContentContainerList,
    IWMPContentPartner,
    IWMPContentPartnerCallback,
    IWMPControls,
    IWMPControls2,
    IWMPControls3,
    IWMPConvert,
    IWMPCore,
    IWMPCore2,
    IWMPCore3,
    IWMPDVD,
    IWMPDownloadCollection,
    IWMPDownloadItem,
    IWMPDownloadItem2,
    IWMPDownloadManager,
    IWMPEffects,
    IWMPEffects2,
    IWMPError,
    IWMPErrorItem,
    IWMPErrorItem2,
    IWMPEvents,
    IWMPEvents2,
    IWMPEvents3,
    IWMPEvents4,
    IWMPFolderMonitorServices,
    IWMPGraphCreation,
    IWMPLibrary,
    IWMPLibrary2,
    IWMPLibraryServices,
    IWMPLibrarySharingServices,
    IWMPMedia,
    IWMPMedia2,
    IWMPMedia3,
    IWMPMediaCollection,
    IWMPMediaCollection2,
    IWMPMediaPluginRegistrar,
    IWMPMetadataPicture,
    IWMPMetadataText,
    IWMPNetwork,
    IWMPNodeRealEstate,
    IWMPNodeRealEstateHost,
    IWMPNodeWindowed,
    IWMPNodeWindowedHost,
    IWMPNodeWindowless,
    IWMPWindowMessageSink,
    IWMPNodeWindowlessHost,
    IWMPPlayer,
    IWMPPlayer2,
    IWMPPlayer3,
    IWMPPlayer4,
    IWMPPlayerApplication,
    IWMPPlayerServices,
    IWMPPlayerServices2,
    IWMPPlaylist,
    IWMPPlaylistArray,
    IWMPPlaylistCollection,
    IWMPPlugin,
    IWMPPluginEnable,
    IWMPPluginUI,
    IWMPQuery,
    IWMPRemoteMediaServices,
    IWMPRenderConfig,
    IWMPServices,
    IWMPSettings,
    IWMPSettings2,
    IWMPSkinManager,
    IWMPStringCollection,
    IWMPStringCollection2,
    IWMPSubscriptionService,
    IWMPSubscriptionService2,
    IWMPSubscriptionServiceCallback,
    IWMPSyncDevice,
    IWMPSyncDevice2,
    IWMPSyncDevice3,
    IWMPSyncServices,
    IWMPTranscodePolicy,
    IWMPUserEventSink,
    IWMPVideoRenderConfig,
    IXFeed,
    IXFeed2,
    IXFeedEnclosure,
    IXFeedEvents,
    IXFeedFolder,
    IXFeedFolderEvents,
    IXFeedItem,
    IXFeedItem2,
    IXFeedsEnum,
    IXFeedsManager
)]
#[derive(Default)]
struct MediaPlayerContractMock {
    invocations: AtomicUsize,
}

impl MediaPlayerContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(MediaPlayerContractMock_Impl);

impl IFeed_Impl for MediaPlayerContractMock_Impl {
    fn Xml(
        &self,
        count: i32,
        sortproperty: FEEDS_XML_SORT_PROPERTY,
        sortorder: FEEDS_XML_SORT_ORDER,
        filterflags: FEEDS_XML_FILTER_FLAGS,
        includeflags: FEEDS_XML_INCLUDE_FLAGS,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Rename(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Url(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUrl(&self, feedurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Move(&self, newparentpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn LastWriteTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Download(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SyncSetting(&self) -> windows_core::Result<FEEDS_SYNC_SETTING> {
        self.not_implemented()
    }
    fn SetSyncSetting(&self, syncsetting: FEEDS_SYNC_SETTING) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Interval(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetInterval(&self, minutes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastDownloadTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LocalEnclosurePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Items(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetItem(&self, itemid: i32) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Link(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Image(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LastBuildDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn PubDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Ttl(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Language(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Copyright(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MaxItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxItemCount(&self, count: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadEnclosuresAutomatically(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDownloadEnclosuresAutomatically(
        &self,
        downloadenclosuresautomatically: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadStatus(&self) -> windows_core::Result<FEEDS_DOWNLOAD_STATUS> {
        self.not_implemented()
    }
    fn LastDownloadError(&self) -> windows_core::Result<FEEDS_DOWNLOAD_ERROR> {
        self.not_implemented()
    }
    fn Merge(
        &self,
        feedxml: &windows_core::BSTR,
        feedurl: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsList(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MarkAllItemsRead(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWatcher(
        &self,
        scope: FEEDS_EVENTS_SCOPE,
        mask: FEEDS_EVENTS_MASK,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn UnreadItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFeed2_Impl for MediaPlayerContractMock_Impl {
    fn GetItemByEffectiveId(
        &self,
        itemeffectiveid: i32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn LastItemDownloadTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Username(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Password(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCredentials(
        &self,
        username: &windows_core::BSTR,
        password: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearCredentials(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFeedEnclosure_Impl for MediaPlayerContractMock_Impl {
    fn Url(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadStatus(&self) -> windows_core::Result<FEEDS_DOWNLOAD_STATUS> {
        self.not_implemented()
    }
    fn LastDownloadError(&self) -> windows_core::Result<FEEDS_DOWNLOAD_ERROR> {
        self.not_implemented()
    }
    fn LocalPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn DownloadUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DownloadMimeType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RemoveFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFile(
        &self,
        downloadurl: &windows_core::BSTR,
        downloadfilepath: &windows_core::BSTR,
        downloadmimetype: &windows_core::BSTR,
        enclosurefilename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFeedEvents_Impl for MediaPlayerContractMock_Impl {
    fn Error(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDeleted(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedRenamed(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedUrlChanged(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedMoved(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloading(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloadCompleted(
        &self,
        path: &windows_core::BSTR,
        error: FEEDS_DOWNLOAD_ERROR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedItemCountChanged(
        &self,
        path: &windows_core::BSTR,
        itemcounttype: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFeedFolder_Impl for MediaPlayerContractMock_Impl {
    fn Feeds(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Subfolders(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn CreateFeed(
        &self,
        feedname: &windows_core::BSTR,
        feedurl: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn CreateSubfolder(
        &self,
        foldername: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn ExistsFeed(
        &self,
        feedname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetFeed(
        &self,
        feedname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn ExistsSubfolder(
        &self,
        foldername: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetSubfolder(
        &self,
        foldername: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Rename(&self, foldername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Move(&self, newparentpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn IsRoot(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn TotalUnreadItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetWatcher(
        &self,
        scope: FEEDS_EVENTS_SCOPE,
        mask: FEEDS_EVENTS_MASK,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IFeedFolderEvents_Impl for MediaPlayerContractMock_Impl {
    fn Error(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderAdded(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderDeleted(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderRenamed(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderMovedFrom(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderMovedTo(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderItemCountChanged(
        &self,
        path: &windows_core::BSTR,
        itemcounttype: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedAdded(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDeleted(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedRenamed(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedUrlChanged(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedMovedFrom(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedMovedTo(
        &self,
        path: &windows_core::BSTR,
        oldpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloading(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloadCompleted(
        &self,
        path: &windows_core::BSTR,
        error: FEEDS_DOWNLOAD_ERROR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedItemCountChanged(
        &self,
        path: &windows_core::BSTR,
        itemcounttype: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFeedItem_Impl for MediaPlayerContractMock_Impl {
    fn Xml(
        &self,
        includeflags: FEEDS_XML_INCLUDE_FLAGS,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Link(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Guid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PubDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Comments(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Author(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Enclosure(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn IsRead(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsRead(
        &self,
        isread: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LastDownloadTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IFeedItem2_Impl for MediaPlayerContractMock_Impl {
    fn EffectiveId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFeedsEnum_Impl for MediaPlayerContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IFeedsManager_Impl for MediaPlayerContractMock_Impl {
    fn RootFolder(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn IsSubscribed(
        &self,
        feedurl: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ExistsFeed(
        &self,
        feedpath: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetFeed(
        &self,
        feedpath: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetFeedByUrl(
        &self,
        feedurl: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn ExistsFolder(
        &self,
        folderpath: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetFolder(
        &self,
        folderpath: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn DeleteFeed(&self, feedpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteFolder(&self, folderpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackgroundSync(&self, action: FEEDS_BACKGROUNDSYNC_ACTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackgroundSyncStatus(&self) -> windows_core::Result<FEEDS_BACKGROUNDSYNC_STATUS> {
        self.not_implemented()
    }
    fn DefaultInterval(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultInterval(&self, minutes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsyncSyncAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Normalize(
        &self,
        feedxmlin: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ItemCountLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IWMPAudioRenderConfig_Impl for MediaPlayerContractMock_Impl {
    fn audioOutputDevice(
        &self,
        pbstroutputdevice: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetaudioOutputDevice(
        &self,
        bstroutputdevice: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPCdrom_Impl for MediaPlayerContractMock_Impl {
    fn driveSpecifier(&self, pbstrdrive: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn playlist(&self) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn eject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPCdromBurn_Impl for MediaPlayerContractMock_Impl {
    fn isAvailable(
        &self,
        bstritem: &windows_core::BSTR,
        pisavailable: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getItemInfo(
        &self,
        bstritem: &windows_core::BSTR,
        pbstrval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn label(&self, pbstrlabel: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setlabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn burnFormat(&self, pwmpbf: *mut WMPBurnFormat) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetburnFormat(&self, wmpbf: WMPBurnFormat) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn burnPlaylist(&self) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn SetburnPlaylist(
        &self,
        pplaylist: windows_core::Ref<'_, IWMPPlaylist>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn refreshStatus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn burnState(&self, pwmpbs: *mut WMPBurnState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn burnProgress(&self, plprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startBurn(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stopBurn(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn erase(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPCdromCollection_Impl for MediaPlayerContractMock_Impl {
    fn count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn item(&self, lindex: i32) -> windows_core::Result<IWMPCdrom> {
        self.not_implemented()
    }
    fn getByDriveSpecifier(
        &self,
        bstrdrivespecifier: &windows_core::BSTR,
    ) -> windows_core::Result<IWMPCdrom> {
        self.not_implemented()
    }
}

impl IWMPCdromRip_Impl for MediaPlayerContractMock_Impl {
    fn ripState(&self, pwmprs: *mut WMPRipState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ripProgress(&self, plprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startRip(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stopRip(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPClosedCaption_Impl for MediaPlayerContractMock_Impl {
    fn SAMIStyle(&self, pbstrsamistyle: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSAMIStyle(&self, bstrsamistyle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SAMILang(&self, pbstrsamilang: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSAMILang(&self, bstrsamilang: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SAMIFileName(&self, pbstrsamifilename: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSAMIFileName(&self, bstrsamifilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn captioningId(&self, pbstrcaptioningid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetcaptioningId(&self, bstrcaptioningid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPClosedCaption2_Impl for MediaPlayerContractMock_Impl {
    fn SAMILangCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getSAMILangName(
        &self,
        nindex: i32,
        pbstrname: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getSAMILangID(&self, nindex: i32, pllangid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SAMIStyleCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getSAMIStyleName(
        &self,
        nindex: i32,
        pbstrname: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPContentContainer_Impl for MediaPlayerContractMock_Impl {
    fn GetID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPrice(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetContentCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetContentPrice(&self, idxcontent: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetContentID(&self, idxcontent: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWMPContentContainerList_Impl for MediaPlayerContractMock_Impl {
    fn GetTransactionType(&self) -> windows_core::Result<WMPTransactionType> {
        self.not_implemented()
    }
    fn GetContainerCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetContainer(&self, idxcontainer: u32) -> windows_core::Result<IWMPContentContainer> {
        self.not_implemented()
    }
}

impl IWMPContentPartner_Impl for MediaPlayerContractMock_Impl {
    fn SetCallback(
        &self,
        pcallback: windows_core::Ref<'_, IWMPContentPartnerCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Notify(
        &self,
        r#type: WMPPartnerNotification,
        pcontext: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemInfo(
        &self,
        bstrinfoname: &windows_core::BSTR,
        pcontext: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetContentPartnerInfo(
        &self,
        bstrinfoname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCommands(
        &self,
        location: &windows_core::BSTR,
        plocationcontext: *const windows::Win32::System::Variant::VARIANT,
        itemlocation: &windows_core::BSTR,
        citemids: u32,
        prgitemids: *const u32,
        pcitemids: *mut u32,
        pprgitems: *mut *mut WMPContextMenuInfo,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeCommand(
        &self,
        dwcommandid: u32,
        location: &windows_core::BSTR,
        plocationcontext: *const windows::Win32::System::Variant::VARIANT,
        itemlocation: &windows_core::BSTR,
        citemids: u32,
        rgitemids: *const u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanBuySilent(
        &self,
        pinfo: windows_core::Ref<'_, IWMPContentContainerList>,
        pbstrtotalprice: *mut windows_core::BSTR,
        psilentok: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Buy(
        &self,
        pinfo: windows_core::Ref<'_, IWMPContentContainerList>,
        cookie: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamingURL(
        &self,
        st: WMPStreamingType,
        pstreamcontext: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Download(
        &self,
        pinfo: windows_core::Ref<'_, IWMPContentContainerList>,
        cookie: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadTrackComplete(
        &self,
        hrresult: windows_core::HRESULT,
        contentid: u32,
        downloadtrackparam: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshLicense(
        &self,
        dwcookie: u32,
        flocal: windows::Win32::Foundation::VARIANT_BOOL,
        bstrurl: &windows_core::BSTR,
        r#type: WMPStreamingType,
        contentid: u32,
        bstrrefreshreason: &windows_core::BSTR,
        preasoncontext: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCatalogURL(
        &self,
        dwcatalogversion: u32,
        dwcatalogschemaversion: u32,
        cataloglcid: u32,
        pdwnewcatalogversion: *mut u32,
        pbstrcatalogurl: *mut windows_core::BSTR,
        pexpirationdate: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTemplate(
        &self,
        task: WMPTaskType,
        location: &windows_core::BSTR,
        pcontext: *const windows::Win32::System::Variant::VARIANT,
        clicklocation: &windows_core::BSTR,
        pclickcontext: *const windows::Win32::System::Variant::VARIANT,
        bstrfilter: &windows_core::BSTR,
        bstrviewparams: &windows_core::BSTR,
        pbstrtemplateurl: *mut windows_core::BSTR,
        ptemplatesize: *mut WMPTemplateSize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateDevice(&self, bstrdevicename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetListContents(
        &self,
        location: &windows_core::BSTR,
        pcontext: *const windows::Win32::System::Variant::VARIANT,
        bstrlisttype: &windows_core::BSTR,
        bstrparams: &windows_core::BSTR,
        dwlistcookie: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Login(
        &self,
        userinfo: &windows::Win32::System::Com::BLOB,
        pwdinfo: &windows::Win32::System::Com::BLOB,
        fusedcachedcreds: windows::Win32::Foundation::VARIANT_BOOL,
        foktocache: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Authenticate(
        &self,
        userinfo: &windows::Win32::System::Com::BLOB,
        pwdinfo: &windows::Win32::System::Com::BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Logout(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendMessage(
        &self,
        bstrmsg: &windows_core::BSTR,
        bstrparam: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StationEvent(
        &self,
        bstrstationeventtype: &windows_core::BSTR,
        stationid: u32,
        playlistindex: u32,
        trackid: u32,
        trackdata: &windows_core::BSTR,
        dwsecondsplayed: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompareContainerListPrices(
        &self,
        plistbase: windows_core::Ref<'_, IWMPContentContainerList>,
        plistcompare: windows_core::Ref<'_, IWMPContentContainerList>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VerifyPermission(
        &self,
        bstrpermission: &windows_core::BSTR,
        pcontext: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPContentPartnerCallback_Impl for MediaPlayerContractMock_Impl {
    fn Notify(
        &self,
        r#type: WMPCallbackNotification,
        pcontext: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BuyComplete(
        &self,
        hrresult: windows_core::HRESULT,
        dwbuycookie: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadTrack(
        &self,
        cookie: u32,
        bstrtrackurl: &windows_core::BSTR,
        dwservicetrackid: u32,
        bstrdownloadparams: &windows_core::BSTR,
        hrdownload: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCatalogVersion(
        &self,
        pdwversion: *mut u32,
        pdwschemaversion: *mut u32,
        plcid: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateDeviceComplete(
        &self,
        bstrdevicename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeView(
        &self,
        bstrtype: &windows_core::BSTR,
        bstrid: &windows_core::BSTR,
        bstrfilter: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddListContents(
        &self,
        dwlistcookie: u32,
        citems: u32,
        prgitems: *const u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ListContentsComplete(
        &self,
        dwlistcookie: u32,
        hrsuccess: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendMessageComplete(
        &self,
        bstrmsg: &windows_core::BSTR,
        bstrparam: &windows_core::BSTR,
        bstrresult: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContentIDsInLibrary(
        &self,
        pccontentids: *mut u32,
        pprgids: *mut *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshLicenseComplete(
        &self,
        dwcookie: u32,
        contentid: u32,
        hrrefresh: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowPopup(
        &self,
        lindex: i32,
        bstrparameters: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VerifyPermissionComplete(
        &self,
        bstrpermission: &windows_core::BSTR,
        pcontext: *const windows::Win32::System::Variant::VARIANT,
        hrpermission: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPControls_Impl for MediaPlayerContractMock_Impl {
    fn get_isAvailable(
        &self,
        bstritem: &windows_core::BSTR,
        pisavailable: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn play(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fastForward(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fastReverse(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentPosition(&self, pdcurrentposition: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetcurrentPosition(&self, dcurrentposition: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentPositionString(
        &self,
        pbstrcurrentposition: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn next(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn previous(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentItem(&self) -> windows_core::Result<IWMPMedia> {
        self.not_implemented()
    }
    fn SetcurrentItem(
        &self,
        piwmpmedia: windows_core::Ref<'_, IWMPMedia>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentMarker(&self, plmarker: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetcurrentMarker(&self, lmarker: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn playItem(&self, piwmpmedia: windows_core::Ref<'_, IWMPMedia>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPControls2_Impl for MediaPlayerContractMock_Impl {
    fn step(&self, lstep: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPControls3_Impl for MediaPlayerContractMock_Impl {
    fn audioLanguageCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAudioLanguageID(&self, lindex: i32, pllangid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAudioLanguageDescription(
        &self,
        lindex: i32,
        pbstrlangdesc: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentAudioLanguage(&self, pllangid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetcurrentAudioLanguage(&self, llangid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentAudioLanguageIndex(&self, plindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetcurrentAudioLanguageIndex(&self, lindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getLanguageName(
        &self,
        llangid: i32,
        pbstrlangname: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentPositionTimecode(
        &self,
        bstrtimecode: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetcurrentPositionTimecode(
        &self,
        bstrtimecode: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPConvert_Impl for MediaPlayerContractMock_Impl {
    fn ConvertFile(
        &self,
        bstrinputfile: &windows_core::BSTR,
        bstrdestinationfolder: &windows_core::BSTR,
        pbstroutputfile: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetErrorURL(&self, pbstrurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPCore_Impl for MediaPlayerContractMock_Impl {
    fn close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn URL(&self, pbstrurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetURL(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn openState(&self, pwmpos: *mut WMPOpenState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn playState(&self, pwmpps: *mut WMPPlayState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn controls(&self) -> windows_core::Result<IWMPControls> {
        self.not_implemented()
    }
    fn settings(&self) -> windows_core::Result<IWMPSettings> {
        self.not_implemented()
    }
    fn currentMedia(&self) -> windows_core::Result<IWMPMedia> {
        self.not_implemented()
    }
    fn SetcurrentMedia(
        &self,
        pmedia: windows_core::Ref<'_, IWMPMedia>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn mediaCollection(&self) -> windows_core::Result<IWMPMediaCollection> {
        self.not_implemented()
    }
    fn playlistCollection(&self) -> windows_core::Result<IWMPPlaylistCollection> {
        self.not_implemented()
    }
    fn versionInfo(&self, pbstrversioninfo: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn launchURL(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn network(&self) -> windows_core::Result<IWMPNetwork> {
        self.not_implemented()
    }
    fn currentPlaylist(&self) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn SetcurrentPlaylist(
        &self,
        ppl: windows_core::Ref<'_, IWMPPlaylist>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn cdromCollection(&self) -> windows_core::Result<IWMPCdromCollection> {
        self.not_implemented()
    }
    fn closedCaption(&self) -> windows_core::Result<IWMPClosedCaption> {
        self.not_implemented()
    }
    fn isOnline(
        &self,
        pfonline: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn error(&self) -> windows_core::Result<IWMPError> {
        self.not_implemented()
    }
    fn status(&self, pbstrstatus: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPCore2_Impl for MediaPlayerContractMock_Impl {
    fn dvd(&self) -> windows_core::Result<IWMPDVD> {
        self.not_implemented()
    }
}

impl IWMPCore3_Impl for MediaPlayerContractMock_Impl {
    fn newPlaylist(
        &self,
        bstrname: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
    ) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn newMedia(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<IWMPMedia> {
        self.not_implemented()
    }
}

impl IWMPDVD_Impl for MediaPlayerContractMock_Impl {
    fn get_isAvailable(
        &self,
        bstritem: &windows_core::BSTR,
        pisavailable: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn domain(&self, strdomain: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn topMenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn titleMenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn back(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPDownloadCollection_Impl for MediaPlayerContractMock_Impl {
    fn id(&self, plid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn item(&self, litem: i32) -> windows_core::Result<IWMPDownloadItem2> {
        self.not_implemented()
    }
    fn startDownload(
        &self,
        bstrsourceurl: &windows_core::BSTR,
        bstrtype: &windows_core::BSTR,
    ) -> windows_core::Result<IWMPDownloadItem2> {
        self.not_implemented()
    }
    fn removeItem(&self, litem: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPDownloadItem_Impl for MediaPlayerContractMock_Impl {
    fn sourceURL(&self, pbstrurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn size(&self, plsize: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn r#type(&self, pbstrtype: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn progress(&self, plprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn downloadState(
        &self,
        pwmpsdls: *mut WMPSubscriptionDownloadState,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPDownloadItem2_Impl for MediaPlayerContractMock_Impl {
    fn getItemInfo(
        &self,
        bstritemname: &windows_core::BSTR,
        pbstrval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPDownloadManager_Impl for MediaPlayerContractMock_Impl {
    fn getDownloadCollection(
        &self,
        lcollectionid: i32,
    ) -> windows_core::Result<IWMPDownloadCollection> {
        self.not_implemented()
    }
    fn createDownloadCollection(&self) -> windows_core::Result<IWMPDownloadCollection> {
        self.not_implemented()
    }
}

impl IWMPEffects_Impl for MediaPlayerContractMock_Impl {
    fn Render(
        &self,
        plevels: *mut TimedLevel,
        hdc: windows::Win32::Graphics::Gdi::HDC,
        prc: *mut windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaInfo(
        &self,
        lchannelcount: i32,
        lsamplerate: i32,
        bstrtitle: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapabilities(&self, pdwcapabilities: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTitle(&self, bstrtitle: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresetTitle(
        &self,
        npreset: i32,
        bstrpresettitle: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresetCount(&self, pnpresetcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentPreset(&self, npreset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPreset(&self, pnpreset: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayPropertyPage(
        &self,
        hwndowner: windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GoFullscreen(&self, ffullscreen: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderFullScreen(&self, plevels: *mut TimedLevel) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPEffects2_Impl for MediaPlayerContractMock_Impl {
    fn SetCore(&self, pplayer: windows_core::Ref<'_, IWMPCore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Create(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destroy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyNewMedia(&self, pmedia: windows_core::Ref<'_, IWMPMedia>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnWindowMessage(
        &self,
        msg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
        plresultparam: *mut windows::Win32::Foundation::LRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderWindowed(
        &self,
        pdata: *mut TimedLevel,
        frequiredrender: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPError_Impl for MediaPlayerContractMock_Impl {
    fn clearErrorQueue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn errorCount(&self, plnumerrors: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_item(&self, dwindex: i32) -> windows_core::Result<IWMPErrorItem> {
        self.not_implemented()
    }
    fn webHelp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPErrorItem_Impl for MediaPlayerContractMock_Impl {
    fn errorCode(&self, phr: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn errorDescription(
        &self,
        pbstrdescription: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn errorContext(
        &self,
        pvarcontext: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn remedy(&self, plremedy: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn customUrl(&self, pbstrcustomurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPErrorItem2_Impl for MediaPlayerContractMock_Impl {
    fn condition(&self, plcondition: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPEvents_Impl for MediaPlayerContractMock_Impl {
    fn OpenStateChange(&self, newstate: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlayStateChange(&self, newstate: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn AudioLanguageChange(&self, langid: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn StatusChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ScriptCommand(&self, sctype: &windows_core::BSTR, param: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn NewStream(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Disconnect(&self, result: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Buffering(&self, start: windows::Win32::Foundation::VARIANT_BOOL) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Error(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Warning(&self, warningtype: i32, param: i32, description: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EndOfStream(&self, result: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PositionChange(&self, oldposition: f64, newposition: f64) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MarkerHit(&self, markernum: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DurationUnitChange(&self, newdurationunit: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CdromMediaChange(&self, cdromnum: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlaylistChange(
        &self,
        playlist: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        change: WMPPlaylistChangeEventType,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CurrentPlaylistChange(&self, change: WMPPlaylistChangeEventType) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CurrentPlaylistItemAvailable(&self, bstritemname: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaChange(&self, item: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CurrentMediaItemAvailable(&self, bstritemname: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CurrentItemChange(
        &self,
        pdispmedia: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaCollectionChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaCollectionAttributeStringAdded(
        &self,
        bstrattribname: &windows_core::BSTR,
        bstrattribval: &windows_core::BSTR,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaCollectionAttributeStringRemoved(
        &self,
        bstrattribname: &windows_core::BSTR,
        bstrattribval: &windows_core::BSTR,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaCollectionAttributeStringChanged(
        &self,
        bstrattribname: &windows_core::BSTR,
        bstroldattribval: &windows_core::BSTR,
        bstrnewattribval: &windows_core::BSTR,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlaylistCollectionChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlaylistCollectionPlaylistAdded(&self, bstrplaylistname: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlaylistCollectionPlaylistRemoved(&self, bstrplaylistname: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlaylistCollectionPlaylistSetAsDeleted(
        &self,
        bstrplaylistname: &windows_core::BSTR,
        varfisdeleted: windows::Win32::Foundation::VARIANT_BOOL,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ModeChange(
        &self,
        modename: &windows_core::BSTR,
        newvalue: windows::Win32::Foundation::VARIANT_BOOL,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaError(
        &self,
        pmediaobject: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OpenPlaylistSwitch(
        &self,
        pitem: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DomainChange(&self, strdomain: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SwitchedToPlayerApplication(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SwitchedToControl(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlayerDockedStateChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PlayerReconnect(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Click(&self, nbutton: i16, nshiftstate: i16, fx: i32, fy: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DoubleClick(&self, nbutton: i16, nshiftstate: i16, fx: i32, fy: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn KeyDown(&self, nkeycode: i16, nshiftstate: i16) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn KeyPress(&self, nkeyascii: i16) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn KeyUp(&self, nkeycode: i16, nshiftstate: i16) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MouseDown(&self, nbutton: i16, nshiftstate: i16, fx: i32, fy: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MouseMove(&self, nbutton: i16, nshiftstate: i16, fx: i32, fy: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MouseUp(&self, nbutton: i16, nshiftstate: i16, fx: i32, fy: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IWMPEvents2_Impl for MediaPlayerContractMock_Impl {
    fn DeviceConnect(&self, pdevice: windows_core::Ref<'_, IWMPSyncDevice>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DeviceDisconnect(&self, pdevice: windows_core::Ref<'_, IWMPSyncDevice>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DeviceStatusChange(
        &self,
        pdevice: windows_core::Ref<'_, IWMPSyncDevice>,
        newstatus: WMPDeviceStatus,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DeviceSyncStateChange(
        &self,
        pdevice: windows_core::Ref<'_, IWMPSyncDevice>,
        newstate: WMPSyncState,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DeviceSyncError(
        &self,
        pdevice: windows_core::Ref<'_, IWMPSyncDevice>,
        pmedia: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CreatePartnershipComplete(
        &self,
        pdevice: windows_core::Ref<'_, IWMPSyncDevice>,
        hrresult: windows_core::HRESULT,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IWMPEvents3_Impl for MediaPlayerContractMock_Impl {
    fn CdromRipStateChange(
        &self,
        pcdromrip: windows_core::Ref<'_, IWMPCdromRip>,
        wmprs: WMPRipState,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CdromRipMediaError(
        &self,
        pcdromrip: windows_core::Ref<'_, IWMPCdromRip>,
        pmedia: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CdromBurnStateChange(
        &self,
        pcdromburn: windows_core::Ref<'_, IWMPCdromBurn>,
        wmpbs: WMPBurnState,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CdromBurnMediaError(
        &self,
        pcdromburn: windows_core::Ref<'_, IWMPCdromBurn>,
        pmedia: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CdromBurnError(
        &self,
        pcdromburn: windows_core::Ref<'_, IWMPCdromBurn>,
        hrerror: windows_core::HRESULT,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn LibraryConnect(&self, plibrary: windows_core::Ref<'_, IWMPLibrary>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn LibraryDisconnect(&self, plibrary: windows_core::Ref<'_, IWMPLibrary>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn FolderScanStateChange(&self, wmpfss: WMPFolderScanState) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn StringCollectionChange(
        &self,
        pdispstringcollection: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        change: WMPStringCollectionChangeEventType,
        lcollectionindex: i32,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaCollectionMediaAdded(
        &self,
        pdispmedia: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn MediaCollectionMediaRemoved(
        &self,
        pdispmedia: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IWMPEvents4_Impl for MediaPlayerContractMock_Impl {
    fn DeviceEstimation(
        &self,
        pdevice: windows_core::Ref<'_, IWMPSyncDevice>,
        hrresult: windows_core::HRESULT,
        qwestimatedusedspace: i64,
        qwestimatedspace: i64,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IWMPFolderMonitorServices_Impl for MediaPlayerContractMock_Impl {
    fn count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn item(&self, lindex: i32, pbstrfolder: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn add(&self, bstrfolder: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn remove(&self, lindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn scanState(&self, pwmpfss: *mut WMPFolderScanState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn currentFolder(&self, pbstrfolder: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn scannedFilesCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addedFilesCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn updateProgress(&self, plprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startScan(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stopScan(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPGraphCreation_Impl for MediaPlayerContractMock_Impl {
    fn GraphCreationPreRender(
        &self,
        pfiltergraph: windows_core::Ref<'_, windows_core::IUnknown>,
        preserved: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GraphCreationPostRender(
        &self,
        pfiltergraph: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGraphCreationFlags(&self, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPLibrary_Impl for MediaPlayerContractMock_Impl {
    fn name(&self, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn r#type(&self, pwmplt: *mut WMPLibraryType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn mediaCollection(&self) -> windows_core::Result<IWMPMediaCollection> {
        self.not_implemented()
    }
    fn isIdentical(
        &self,
        piwmplibrary: windows_core::Ref<'_, IWMPLibrary>,
        pvbool: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPLibrary2_Impl for MediaPlayerContractMock_Impl {
    fn getItemInfo(
        &self,
        bstritemname: &windows_core::BSTR,
        pbstrval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPLibraryServices_Impl for MediaPlayerContractMock_Impl {
    fn getCountByType(&self, wmplt: WMPLibraryType, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getLibraryByType(
        &self,
        wmplt: WMPLibraryType,
        lindex: i32,
    ) -> windows_core::Result<IWMPLibrary> {
        self.not_implemented()
    }
}

impl IWMPLibrarySharingServices_Impl for MediaPlayerContractMock_Impl {
    fn isLibraryShared(
        &self,
        pvbshared: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isLibrarySharingEnabled(
        &self,
        pvbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn showLibrarySharing(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPMedia_Impl for MediaPlayerContractMock_Impl {
    fn get_isIdentical(
        &self,
        piwmpmedia: windows_core::Ref<'_, IWMPMedia>,
        pvbool: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn sourceURL(&self, pbstrsourceurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn name(&self, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setname(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn imageSourceWidth(&self, pwidth: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn imageSourceHeight(&self, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn markerCount(&self, pmarkercount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getMarkerTime(&self, markernum: i32, pmarkertime: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getMarkerName(
        &self,
        markernum: i32,
        pbstrmarkername: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn duration(&self, pduration: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn durationString(&self, pbstrduration: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn attributeCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAttributeName(
        &self,
        lindex: i32,
        pbstritemname: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getItemInfo(
        &self,
        bstritemname: &windows_core::BSTR,
        pbstrval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setItemInfo(
        &self,
        bstritemname: &windows_core::BSTR,
        bstrval: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getItemInfoByAtom(
        &self,
        latom: i32,
        pbstrval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isMemberOf(
        &self,
        pplaylist: windows_core::Ref<'_, IWMPPlaylist>,
        pvarfismemberof: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isReadOnlyItem(
        &self,
        bstritemname: &windows_core::BSTR,
        pvarfisreadonly: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPMedia2_Impl for MediaPlayerContractMock_Impl {
    fn error(&self) -> windows_core::Result<IWMPErrorItem> {
        self.not_implemented()
    }
}

impl IWMPMedia3_Impl for MediaPlayerContractMock_Impl {
    fn getAttributeCountByType(
        &self,
        bstrtype: &windows_core::BSTR,
        bstrlanguage: &windows_core::BSTR,
        plcount: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getItemInfoByType(
        &self,
        bstrtype: &windows_core::BSTR,
        bstrlanguage: &windows_core::BSTR,
        lindex: i32,
        pvarvalue: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPMediaCollection_Impl for MediaPlayerContractMock_Impl {
    fn add(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<IWMPMedia> {
        self.not_implemented()
    }
    fn getAll(&self) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn getByName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn getByGenre(&self, bstrgenre: &windows_core::BSTR) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn getByAuthor(&self, bstrauthor: &windows_core::BSTR) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn getByAlbum(&self, bstralbum: &windows_core::BSTR) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn getByAttribute(
        &self,
        bstrattribute: &windows_core::BSTR,
        bstrvalue: &windows_core::BSTR,
    ) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn remove(
        &self,
        pitem: windows_core::Ref<'_, IWMPMedia>,
        varfdeletefile: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAttributeStringCollection(
        &self,
        bstrattribute: &windows_core::BSTR,
        bstrmediatype: &windows_core::BSTR,
    ) -> windows_core::Result<IWMPStringCollection> {
        self.not_implemented()
    }
    fn getMediaAtom(
        &self,
        bstritemname: &windows_core::BSTR,
        platom: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setDeleted(
        &self,
        pitem: windows_core::Ref<'_, IWMPMedia>,
        varfisdeleted: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isDeleted(
        &self,
        pitem: windows_core::Ref<'_, IWMPMedia>,
        pvarfisdeleted: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPMediaCollection2_Impl for MediaPlayerContractMock_Impl {
    fn createQuery(&self) -> windows_core::Result<IWMPQuery> {
        self.not_implemented()
    }
    fn getPlaylistByQuery(
        &self,
        pquery: windows_core::Ref<'_, IWMPQuery>,
        bstrmediatype: &windows_core::BSTR,
        bstrsortattribute: &windows_core::BSTR,
        fsortascending: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn getStringCollectionByQuery(
        &self,
        bstrattribute: &windows_core::BSTR,
        pquery: windows_core::Ref<'_, IWMPQuery>,
        bstrmediatype: &windows_core::BSTR,
        bstrsortattribute: &windows_core::BSTR,
        fsortascending: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<IWMPStringCollection> {
        self.not_implemented()
    }
    fn getByAttributeAndMediaType(
        &self,
        bstrattribute: &windows_core::BSTR,
        bstrvalue: &windows_core::BSTR,
        bstrmediatype: &windows_core::BSTR,
    ) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
}

impl IWMPMediaPluginRegistrar_Impl for MediaPlayerContractMock_Impl {
    fn WMPRegisterPlayerPlugin(
        &self,
        pwszfriendlyname: &windows_core::PCWSTR,
        pwszdescription: &windows_core::PCWSTR,
        pwszuninstallstring: &windows_core::PCWSTR,
        dwpriority: u32,
        guidplugintype: &windows_core::GUID,
        clsid: &windows_core::GUID,
        cmediatypes: u32,
        pmediatypes: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMPUnRegisterPlayerPlugin(
        &self,
        guidplugintype: &windows_core::GUID,
        clsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPMetadataPicture_Impl for MediaPlayerContractMock_Impl {
    fn mimeType(&self, pbstrmimetype: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pictureType(&self, pbstrpicturetype: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn description(&self, pbstrdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn URL(&self, pbstrurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPMetadataText_Impl for MediaPlayerContractMock_Impl {
    fn description(&self, pbstrdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn text(&self, pbstrtext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPNetwork_Impl for MediaPlayerContractMock_Impl {
    fn bandWidth(&self, plbandwidth: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn recoveredPackets(&self, plrecoveredpackets: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn sourceProtocol(
        &self,
        pbstrsourceprotocol: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn receivedPackets(&self, plreceivedpackets: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn lostPackets(&self, pllostpackets: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn receptionQuality(&self, plreceptionquality: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn bufferingCount(&self, plbufferingcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn bufferingProgress(&self, plbufferingprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn bufferingTime(&self, plbufferingtime: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetbufferingTime(&self, lbufferingtime: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn frameRate(&self, plframerate: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn maxBitRate(&self, plbitrate: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn bitRate(&self, plbitrate: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProxySettings(
        &self,
        bstrprotocol: &windows_core::BSTR,
        plproxysetting: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setProxySettings(
        &self,
        bstrprotocol: &windows_core::BSTR,
        lproxysetting: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProxyName(
        &self,
        bstrprotocol: &windows_core::BSTR,
        pbstrproxyname: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setProxyName(
        &self,
        bstrprotocol: &windows_core::BSTR,
        bstrproxyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProxyPort(
        &self,
        bstrprotocol: &windows_core::BSTR,
        lproxyport: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setProxyPort(
        &self,
        bstrprotocol: &windows_core::BSTR,
        lproxyport: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProxyExceptionList(
        &self,
        bstrprotocol: &windows_core::BSTR,
        pbstrexceptionlist: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setProxyExceptionList(
        &self,
        bstrprotocol: &windows_core::BSTR,
        pbstrexceptionlist: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProxyBypassForLocal(
        &self,
        bstrprotocol: &windows_core::BSTR,
        pfbypassforlocal: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setProxyBypassForLocal(
        &self,
        bstrprotocol: &windows_core::BSTR,
        fbypassforlocal: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn maxBandwidth(&self, lmaxbandwidth: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetmaxBandwidth(&self, lmaxbandwidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn downloadProgress(&self, pldownloadprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn encodedFrameRate(&self, plframerate: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn framesSkipped(&self, plframes: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPNodeRealEstate_Impl for MediaPlayerContractMock_Impl {
    fn GetDesiredSize(
        &self,
        psize: *mut windows::Win32::Foundation::SIZE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRects(
        &self,
        psrc: *const windows::Win32::Foundation::RECT,
        pdest: *const windows::Win32::Foundation::RECT,
        pclip: *const windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRects(
        &self,
        psrc: *mut windows::Win32::Foundation::RECT,
        pdest: *mut windows::Win32::Foundation::RECT,
        pclip: *mut windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWindowless(&self, fwindowless: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindowless(&self, pfwindowless: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFullScreen(&self, ffullscreen: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFullScreen(&self, pffullscreen: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPNodeRealEstateHost_Impl for MediaPlayerContractMock_Impl {
    fn OnDesiredSizeChange(
        &self,
        psize: *mut windows::Win32::Foundation::SIZE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFullScreenTransition(&self, ffullscreen: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPNodeWindowed_Impl for MediaPlayerContractMock_Impl {
    fn SetOwnerWindow(&self, hwnd: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOwnerWindow(&self, phwnd: *mut isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPNodeWindowedHost_Impl for MediaPlayerContractMock_Impl {
    fn OnWindowMessageFromRenderer(
        &self,
        umsg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
        plret: *mut windows::Win32::Foundation::LRESULT,
        pfhandled: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPNodeWindowless_Impl for MediaPlayerContractMock_Impl {
    fn OnDraw(
        &self,
        hdc: isize,
        prcdraw: *const windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPWindowMessageSink_Impl for MediaPlayerContractMock_Impl {
    fn OnWindowMessage(
        &self,
        umsg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
        plret: *mut windows::Win32::Foundation::LRESULT,
        pfhandled: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPNodeWindowlessHost_Impl for MediaPlayerContractMock_Impl {
    fn InvalidateRect(
        &self,
        prc: *const windows::Win32::Foundation::RECT,
        ferase: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlayer_Impl for MediaPlayerContractMock_Impl {
    fn enabled(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setenabled(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fullScreen(
        &self,
        pbfullscreen: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetfullScreen(
        &self,
        bfullscreen: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enableContextMenu(
        &self,
        pbenablecontextmenu: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetenableContextMenu(
        &self,
        benablecontextmenu: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetuiMode(&self, bstrmode: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn uiMode(&self, pbstrmode: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlayer2_Impl for MediaPlayerContractMock_Impl {
    fn enabled(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setenabled(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fullScreen(
        &self,
        pbfullscreen: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetfullScreen(
        &self,
        bfullscreen: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enableContextMenu(
        &self,
        pbenablecontextmenu: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetenableContextMenu(
        &self,
        benablecontextmenu: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetuiMode(&self, bstrmode: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn uiMode(&self, pbstrmode: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stretchToFit(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetstretchToFit(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn windowlessVideo(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetwindowlessVideo(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlayer3_Impl for MediaPlayerContractMock_Impl {
    fn enabled(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setenabled(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fullScreen(
        &self,
        pbfullscreen: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetfullScreen(
        &self,
        bfullscreen: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enableContextMenu(
        &self,
        pbenablecontextmenu: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetenableContextMenu(
        &self,
        benablecontextmenu: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetuiMode(&self, bstrmode: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn uiMode(&self, pbstrmode: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stretchToFit(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetstretchToFit(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn windowlessVideo(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetwindowlessVideo(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlayer4_Impl for MediaPlayerContractMock_Impl {
    fn enabled(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setenabled(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fullScreen(
        &self,
        pbfullscreen: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetfullScreen(
        &self,
        bfullscreen: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enableContextMenu(
        &self,
        pbenablecontextmenu: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetenableContextMenu(
        &self,
        benablecontextmenu: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetuiMode(&self, bstrmode: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn uiMode(&self, pbstrmode: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stretchToFit(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetstretchToFit(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn windowlessVideo(
        &self,
        pbenabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetwindowlessVideo(
        &self,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isRemote(
        &self,
        pvarfisremote: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn playerApplication(&self) -> windows_core::Result<IWMPPlayerApplication> {
        self.not_implemented()
    }
    fn openPlayer(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlayerApplication_Impl for MediaPlayerContractMock_Impl {
    fn switchToPlayerApplication(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn switchToControl(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn playerDocked(
        &self,
        pbplayerdocked: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn hasDisplay(
        &self,
        pbhasdisplay: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlayerServices_Impl for MediaPlayerContractMock_Impl {
    fn activateUIPlugin(&self, bstrplugin: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setTaskPane(&self, bstrtaskpane: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setTaskPaneURL(
        &self,
        bstrtaskpane: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        bstrfriendlyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlayerServices2_Impl for MediaPlayerContractMock_Impl {
    fn setBackgroundProcessingPriority(
        &self,
        bstrpriority: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlaylist_Impl for MediaPlayerContractMock_Impl {
    fn count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn name(&self, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setname(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn attributeCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_attributeName(
        &self,
        lindex: i32,
        pbstrattributename: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_item(&self, lindex: i32) -> windows_core::Result<IWMPMedia> {
        self.not_implemented()
    }
    fn getItemInfo(
        &self,
        bstrname: &windows_core::BSTR,
        pbstrval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setItemInfo(
        &self,
        bstrname: &windows_core::BSTR,
        bstrvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_isIdentical(
        &self,
        piwmpplaylist: windows_core::Ref<'_, IWMPPlaylist>,
        pvbool: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn insertItem(
        &self,
        lindex: i32,
        piwmpmedia: windows_core::Ref<'_, IWMPMedia>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn appendItem(&self, piwmpmedia: windows_core::Ref<'_, IWMPMedia>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeItem(&self, piwmpmedia: windows_core::Ref<'_, IWMPMedia>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn moveItem(&self, lindexold: i32, lindexnew: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPlaylistArray_Impl for MediaPlayerContractMock_Impl {
    fn count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn item(&self, lindex: i32) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
}

impl IWMPPlaylistCollection_Impl for MediaPlayerContractMock_Impl {
    fn newPlaylist(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
    fn getAll(&self) -> windows_core::Result<IWMPPlaylistArray> {
        self.not_implemented()
    }
    fn getByName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IWMPPlaylistArray> {
        self.not_implemented()
    }
    fn remove(&self, pitem: windows_core::Ref<'_, IWMPPlaylist>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setDeleted(
        &self,
        pitem: windows_core::Ref<'_, IWMPPlaylist>,
        varfisdeleted: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isDeleted(
        &self,
        pitem: windows_core::Ref<'_, IWMPPlaylist>,
        pvarfisdeleted: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn importPlaylist(
        &self,
        pitem: windows_core::Ref<'_, IWMPPlaylist>,
    ) -> windows_core::Result<IWMPPlaylist> {
        self.not_implemented()
    }
}

impl IWMPPlugin_Impl for MediaPlayerContractMock_Impl {
    fn Init(&self, dwplaybackcontext: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetID(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCaps(&self, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdviseWMPServices(
        &self,
        pwmpservices: windows_core::Ref<'_, IWMPServices>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnAdviseWMPServices(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPluginEnable_Impl for MediaPlayerContractMock_Impl {
    fn SetEnable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnable(&self, pfenable: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPPluginUI_Impl for MediaPlayerContractMock_Impl {
    fn SetCore(&self, pcore: windows_core::Ref<'_, IWMPCore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Create(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        phwndwindow: *mut windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destroy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayPropertyPage(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        pwszname: &windows_core::PCWSTR,
        pvarproperty: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(
        &self,
        pwszname: &windows_core::PCWSTR,
        pvarproperty: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateAccelerator(
        &self,
        lpmsg: *mut windows::Win32::UI::WindowsAndMessaging::MSG,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPQuery_Impl for MediaPlayerContractMock_Impl {
    fn addCondition(
        &self,
        bstrattribute: &windows_core::BSTR,
        bstroperator: &windows_core::BSTR,
        bstrvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn beginNextGroup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPRemoteMediaServices_Impl for MediaPlayerContractMock_Impl {
    fn GetServiceType(&self, pbstrtype: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationName(&self, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptableObject(
        &self,
        pbstrname: *mut windows_core::BSTR,
        ppdispatch: windows_core::OutRef<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCustomUIMode(&self, pbstrfile: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPRenderConfig_Impl for MediaPlayerContractMock_Impl {
    fn SetinProcOnly(&self, finproc: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn inProcOnly(&self, pfinproc: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPServices_Impl for MediaPlayerContractMock_Impl {
    fn GetStreamTime(&self, prt: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamState(&self, pstate: *mut WMPServices_StreamState) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSettings_Impl for MediaPlayerContractMock_Impl {
    fn get_isAvailable(
        &self,
        bstritem: &windows_core::BSTR,
        pisavailable: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn autoStart(
        &self,
        pfautostart: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetautoStart(
        &self,
        fautostart: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn baseURL(&self, pbstrbaseurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetbaseURL(&self, bstrbaseurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn defaultFrame(&self, pbstrdefaultframe: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetdefaultFrame(&self, bstrdefaultframe: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn invokeURLs(
        &self,
        pfinvokeurls: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetinvokeURLs(
        &self,
        finvokeurls: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn mute(
        &self,
        pfmute: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setmute(&self, fmute: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn playCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetplayCount(&self, lcount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn rate(&self, pdrate: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setrate(&self, drate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn balance(&self, plbalance: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setbalance(&self, lbalance: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn volume(&self, plvolume: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setvolume(&self, lvolume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getMode(
        &self,
        bstrmode: &windows_core::BSTR,
        pvarfmode: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setMode(
        &self,
        bstrmode: &windows_core::BSTR,
        varfmode: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enableErrorDialogs(
        &self,
        pfenableerrordialogs: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetenableErrorDialogs(
        &self,
        fenableerrordialogs: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSettings2_Impl for MediaPlayerContractMock_Impl {
    fn defaultAudioLanguage(&self, pllangid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn mediaAccessRights(&self, pbstrrights: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn requestMediaAccessRights(
        &self,
        bstrdesiredaccess: &windows_core::BSTR,
        pvbaccepted: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSkinManager_Impl for MediaPlayerContractMock_Impl {
    fn SetVisualStyle(&self, bstrpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPStringCollection_Impl for MediaPlayerContractMock_Impl {
    fn count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn item(&self, lindex: i32, pbstrstring: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPStringCollection2_Impl for MediaPlayerContractMock_Impl {
    fn isIdentical(
        &self,
        piwmpstringcollection2: windows_core::Ref<'_, IWMPStringCollection2>,
        pvbool: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getItemInfo(
        &self,
        lcollectionindex: i32,
        bstritemname: &windows_core::BSTR,
        pbstrvalue: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAttributeCountByType(
        &self,
        lcollectionindex: i32,
        bstrtype: &windows_core::BSTR,
        bstrlanguage: &windows_core::BSTR,
        plcount: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getItemInfoByType(
        &self,
        lcollectionindex: i32,
        bstrtype: &windows_core::BSTR,
        bstrlanguage: &windows_core::BSTR,
        lattributeindex: i32,
        pvarvalue: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSubscriptionService_Impl for MediaPlayerContractMock_Impl {
    fn allowPlay(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        pmedia: windows_core::Ref<'_, IWMPMedia>,
        pfallowplay: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn allowCDBurn(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        pplaylist: windows_core::Ref<'_, IWMPPlaylist>,
        pfallowburn: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn allowPDATransfer(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        pplaylist: windows_core::Ref<'_, IWMPPlaylist>,
        pfallowtransfer: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startBackgroundProcessing(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSubscriptionService2_Impl for MediaPlayerContractMock_Impl {
    fn stopBackgroundProcessing(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn serviceEvent(&self, event: WMPSubscriptionServiceEvent) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn deviceAvailable(
        &self,
        bstrdevicename: &windows_core::BSTR,
        pcb: windows_core::Ref<'_, IWMPSubscriptionServiceCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn prepareForSync(
        &self,
        bstrfilename: &windows_core::BSTR,
        bstrdevicename: &windows_core::BSTR,
        pcb: windows_core::Ref<'_, IWMPSubscriptionServiceCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSubscriptionServiceCallback_Impl for MediaPlayerContractMock_Impl {
    fn onComplete(&self, hrresult: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSyncDevice_Impl for MediaPlayerContractMock_Impl {
    fn friendlyName(&self, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetfriendlyName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn deviceName(&self, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn deviceId(&self, pbstrdeviceid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn partnershipIndex(&self, plindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn connected(
        &self,
        pvbconnected: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn status(&self, pwmpds: *mut WMPDeviceStatus) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn syncState(&self, pwmpss: *mut WMPSyncState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn progress(&self, plprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getItemInfo(
        &self,
        bstritemname: &windows_core::BSTR,
        pbstrval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createPartnership(
        &self,
        vbshowui: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn deletePartnership(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn showSettings(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isIdentical(
        &self,
        pdevice: windows_core::Ref<'_, IWMPSyncDevice>,
        pvbool: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSyncDevice2_Impl for MediaPlayerContractMock_Impl {
    fn setItemInfo(
        &self,
        bstritemname: &windows_core::BSTR,
        bstrval: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSyncDevice3_Impl for MediaPlayerContractMock_Impl {
    fn estimateSyncSize(
        &self,
        pnonruleplaylist: windows_core::Ref<'_, IWMPPlaylist>,
        prulesplaylist: windows_core::Ref<'_, IWMPPlaylist>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn cancelEstimation(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPSyncServices_Impl for MediaPlayerContractMock_Impl {
    fn deviceCount(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getDevice(&self, lindex: i32) -> windows_core::Result<IWMPSyncDevice> {
        self.not_implemented()
    }
}

impl IWMPTranscodePolicy_Impl for MediaPlayerContractMock_Impl {
    fn allowTranscode(
        &self,
        pvballow: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPUserEventSink_Impl for MediaPlayerContractMock_Impl {
    fn NotifyUserEvent(&self, eventcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPVideoRenderConfig_Impl for MediaPlayerContractMock_Impl {
    fn SetpresenterActivate(
        &self,
        pactivate: windows_core::Ref<'_, windows::Win32::Media::MediaFoundation::IMFActivate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXFeed_Impl for MediaPlayerContractMock_Impl {
    fn Xml(
        &self,
        uiitemcount: u32,
        sortproperty: FEEDS_XML_SORT_PROPERTY,
        sortorder: FEEDS_XML_SORT_ORDER,
        filterflags: FEEDS_XML_FILTER_FLAGS,
        includeflags: FEEDS_XML_INCLUDE_FLAGS,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Rename(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Url(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetUrl(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Move(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parent(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastWriteTime(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Download(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SyncSetting(&self) -> windows_core::Result<FEEDS_SYNC_SETTING> {
        self.not_implemented()
    }
    fn SetSyncSetting(&self, fss: FEEDS_SYNC_SETTING) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Interval(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterval(&self, uiinterval: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastDownloadTime(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn LocalEnclosurePath(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Items(&self) -> windows_core::Result<IXFeedsEnum> {
        self.not_implemented()
    }
    fn GetItem(
        &self,
        uiid: u32,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MarkAllItemsRead(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxItemCount(&self, uimaxitemcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadEnclosuresAutomatically(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetDownloadEnclosuresAutomatically(
        &self,
        bdownloadenclosuresautomatically: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadStatus(&self) -> windows_core::Result<FEEDS_DOWNLOAD_STATUS> {
        self.not_implemented()
    }
    fn LastDownloadError(&self) -> windows_core::Result<FEEDS_DOWNLOAD_ERROR> {
        self.not_implemented()
    }
    fn Merge(
        &self,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        pszurl: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadUrl(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Title(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Link(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Image(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn LastBuildDate(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn PubDate(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn Ttl(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Language(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Copyright(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsList(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetWatcher(
        &self,
        scope: FEEDS_EVENTS_SCOPE,
        mask: FEEDS_EVENTS_MASK,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnreadItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IXFeed2_Impl for MediaPlayerContractMock_Impl {
    fn GetItemByEffectiveId(
        &self,
        uieffectiveid: u32,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastItemDownloadTime(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn Username(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Password(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetCredentials(
        &self,
        pszusername: &windows_core::PCWSTR,
        pszpassword: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearCredentials(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXFeedEnclosure_Impl for MediaPlayerContractMock_Impl {
    fn Url(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAsyncDownload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadStatus(&self) -> windows_core::Result<FEEDS_DOWNLOAD_STATUS> {
        self.not_implemented()
    }
    fn LastDownloadError(&self) -> windows_core::Result<FEEDS_DOWNLOAD_ERROR> {
        self.not_implemented()
    }
    fn LocalPath(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Parent(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadUrl(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn DownloadMimeType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn RemoveFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFile(
        &self,
        pszdownloadurl: &windows_core::PCWSTR,
        pszdownloadfilepath: &windows_core::PCWSTR,
        pszdownloadmimetype: &windows_core::PCWSTR,
        pszenclosurefilename: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXFeedEvents_Impl for MediaPlayerContractMock_Impl {
    fn Error(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDeleted(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedRenamed(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedUrlChanged(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedMoved(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloading(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloadCompleted(
        &self,
        pszpath: &windows_core::PCWSTR,
        fde: FEEDS_DOWNLOAD_ERROR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedItemCountChanged(
        &self,
        pszpath: &windows_core::PCWSTR,
        feicfflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXFeedFolder_Impl for MediaPlayerContractMock_Impl {
    fn Feeds(&self) -> windows_core::Result<IXFeedsEnum> {
        self.not_implemented()
    }
    fn Subfolders(&self) -> windows_core::Result<IXFeedsEnum> {
        self.not_implemented()
    }
    fn CreateFeed(
        &self,
        pszname: &windows_core::PCWSTR,
        pszurl: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSubfolder(
        &self,
        pszname: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExistsFeed(
        &self,
        pszname: &windows_core::PCWSTR,
        pbfeedexists: *const windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExistsSubfolder(
        &self,
        pszname: &windows_core::PCWSTR,
        pbsubfolderexists: *const windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFeed(
        &self,
        pszname: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubfolder(
        &self,
        pszname: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Rename(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Move(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parent(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRoot(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetWatcher(
        &self,
        scope: FEEDS_EVENTS_SCOPE,
        mask: FEEDS_EVENTS_MASK,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TotalUnreadItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn TotalItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IXFeedFolderEvents_Impl for MediaPlayerContractMock_Impl {
    fn Error(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderAdded(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderDeleted(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderRenamed(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderMovedFrom(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderMovedTo(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderItemCountChanged(
        &self,
        pszpath: &windows_core::PCWSTR,
        feicfflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedAdded(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDeleted(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedRenamed(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedUrlChanged(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedMovedFrom(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedMovedTo(
        &self,
        pszpath: &windows_core::PCWSTR,
        pszoldpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloading(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedDownloadCompleted(
        &self,
        pszpath: &windows_core::PCWSTR,
        fde: FEEDS_DOWNLOAD_ERROR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeedItemCountChanged(
        &self,
        pszpath: &windows_core::PCWSTR,
        feicfflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXFeedItem_Impl for MediaPlayerContractMock_Impl {
    fn Xml(
        &self,
        fxif: FEEDS_XML_INCLUDE_FLAGS,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn Title(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Link(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Guid(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn PubDate(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn Comments(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Author(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Enclosure(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRead(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsRead(&self, bisread: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Parent(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadUrl(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn LastDownloadTime(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
}

impl IXFeedItem2_Impl for MediaPlayerContractMock_Impl {
    fn EffectiveId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IXFeedsEnum_Impl for MediaPlayerContractMock_Impl {
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Item(
        &self,
        uiindex: u32,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXFeedsManager_Impl for MediaPlayerContractMock_Impl {
    fn RootFolder(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSubscribed(
        &self,
        pszurl: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ExistsFeed(
        &self,
        pszpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFeed(
        &self,
        pszpath: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFeedByUrl(
        &self,
        pszurl: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExistsFolder(
        &self,
        pszpath: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFolder(
        &self,
        pszpath: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteFeed(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteFolder(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackgroundSync(&self, fbsa: FEEDS_BACKGROUNDSYNC_ACTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackgroundSyncStatus(&self) -> windows_core::Result<FEEDS_BACKGROUNDSYNC_STATUS> {
        self.not_implemented()
    }
    fn DefaultInterval(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDefaultInterval(&self, uiinterval: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsyncSyncAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Normalize(
        &self,
        pstreamin: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn ItemCountLimit(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

#[test]
fn media_player_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MediaPlayerContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IFeed>();
            let _ = (interface.vtable().Xml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastWriteTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Download)(interface.as_raw());
            let _ = (interface.vtable().AsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().CancelAsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().SyncSetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSyncSetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Interval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalEnclosurePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Items)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Link)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastBuildDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PubDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ttl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Language)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Copyright)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadEnclosuresAutomatically)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDownloadEnclosuresAutomatically)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Merge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarkAllItemsRead)(interface.as_raw());
            let _ = (interface.vtable().GetWatcher)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnreadItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ItemCount)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IFeed2>();
            let _ = (interface.vtable().GetItemByEffectiveId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().LastItemDownloadTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Username)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Password)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearCredentials)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFeedEnclosure>();
            let _ = (interface.vtable().Url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().CancelAsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().DownloadStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadMimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFile)(interface.as_raw());
            let _ = (interface.vtable().SetFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFeedEvents>();
            let _ = (interface.vtable().Error)(interface.as_raw());
            let _ = (interface.vtable().FeedDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedRenamed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedUrlChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedMoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedDownloading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedDownloadCompleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedItemCountChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFeedFolder>();
            let _ = (interface.vtable().Feeds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Subfolders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSubfolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsSubfolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSubfolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRoot)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TotalUnreadItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWatcher)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFeedFolderEvents>();
            let _ = (interface.vtable().Error)(interface.as_raw());
            let _ = (interface.vtable().FolderAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FolderDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FolderRenamed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FolderMovedFrom)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FolderMovedTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FolderItemCountChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedRenamed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedUrlChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedMovedFrom)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedMovedTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedDownloading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedDownloadCompleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedItemCountChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFeedItem>();
            let _ = (interface.vtable().Xml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Link)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Guid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PubDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Comments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Author)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enclosure)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsRead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().DownloadUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFeedItem2>();
            let _ = (interface.vtable().EffectiveId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFeedsEnum>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFeedsManager>();
            let _ = (interface.vtable().RootFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSubscribed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeedByUrl)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteFeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackgroundSync)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().BackgroundSyncStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsyncSyncAll)(interface.as_raw());
            let _ = (interface.vtable().Normalize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ItemCountLimit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPAudioRenderConfig>();
            let _ = (interface.vtable().audioOutputDevice)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetaudioOutputDevice)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPCdrom>();
            let _ = (interface.vtable().driveSpecifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playlist)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().eject)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPCdromBurn>();
            let _ = (interface.vtable().isAvailable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().burnFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetburnFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().burnPlaylist)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetburnPlaylist)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().refreshStatus)(interface.as_raw());
            let _ = (interface.vtable().burnState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().burnProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startBurn)(interface.as_raw());
            let _ = (interface.vtable().stopBurn)(interface.as_raw());
            let _ = (interface.vtable().erase)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPCdromCollection>();
            let _ = (interface.vtable().count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getByDriveSpecifier)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPCdromRip>();
            let _ = (interface.vtable().ripState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ripProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startRip)(interface.as_raw());
            let _ = (interface.vtable().stopRip)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPClosedCaption>();
            let _ = (interface.vtable().SAMIStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSAMIStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SAMILang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSAMILang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SAMIFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSAMIFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().captioningId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcaptioningId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPClosedCaption2>();
            let _ = (interface.vtable().SAMILangCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getSAMILangName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getSAMILangID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SAMIStyleCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getSAMIStyleName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPContentContainer>();
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentPrice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetContentID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPContentContainerList>();
            let _ = (interface.vtable().GetTransactionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContainerCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContainer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPContentPartner>();
            let _ = (interface.vtable().SetCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetContentPartnerInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCommands)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InvokeCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CanBuySilent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Buy)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStreamingURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Download)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadTrackComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RefreshLicense)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCatalogURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTemplate)(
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
            let _ = (interface.vtable().UpdateDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListContents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Login)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Authenticate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Logout)(interface.as_raw());
            let _ = (interface.vtable().SendMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StationEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CompareContainerListPrices)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().VerifyPermission)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPContentPartnerCallback>();
            let _ = (interface.vtable().Notify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BuyComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadTrack)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCatalogVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().UpdateDeviceComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeView)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddListContents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ListContentsComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendMessageComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetContentIDsInLibrary)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RefreshLicenseComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ShowPopup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().VerifyPermissionComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPControls>();
            let _ = (interface.vtable().get_isAvailable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().play)(interface.as_raw());
            let _ = (interface.vtable().stop)(interface.as_raw());
            let _ = (interface.vtable().pause)(interface.as_raw());
            let _ = (interface.vtable().fastForward)(interface.as_raw());
            let _ = (interface.vtable().fastReverse)(interface.as_raw());
            let _ = (interface.vtable().currentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentPosition)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().currentPositionString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().next)(interface.as_raw());
            let _ = (interface.vtable().previous)(interface.as_raw());
            let _ = (interface.vtable().currentItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentMarker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentMarker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPControls2>();
            let _ = (interface.vtable().step)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPControls3>();
            let _ = (interface.vtable().audioLanguageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAudioLanguageID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getAudioLanguageDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().currentAudioLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentAudioLanguage)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().currentAudioLanguageIndex)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetcurrentAudioLanguageIndex)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().getLanguageName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().currentPositionTimecode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetcurrentPositionTimecode)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPConvert>();
            let _ = (interface.vtable().ConvertFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetErrorURL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPCore>();
            let _ = (interface.vtable().close)(interface.as_raw());
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().openState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().controls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().settings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mediaCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playlistCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().versionInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().launchURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().network)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentPlaylist)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentPlaylist)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cdromCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().closedCaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isOnline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().error)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPCore2>();
            let _ = (interface.vtable().dvd)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPCore3>();
            let _ = (interface.vtable().newPlaylist)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().newMedia)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPDVD>();
            let _ = (interface.vtable().get_isAvailable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().domain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().topMenu)(interface.as_raw());
            let _ = (interface.vtable().titleMenu)(interface.as_raw());
            let _ = (interface.vtable().back)(interface.as_raw());
            let _ = (interface.vtable().resume)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPDownloadCollection>();
            let _ = (interface.vtable().id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().startDownload)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().removeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPDownloadItem>();
            let _ = (interface.vtable().sourceURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().progress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().downloadState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pause)(interface.as_raw());
            let _ = (interface.vtable().resume)(interface.as_raw());
            let _ = (interface.vtable().cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPDownloadItem2>();
            let _ = (interface.vtable().getItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPDownloadManager>();
            let _ = (interface.vtable().getDownloadCollection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createDownloadCollection)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPEffects>();
            let _ = (interface.vtable().Render)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MediaInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPresetTitle)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPresetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentPreset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPreset)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DisplayPropertyPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GoFullscreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenderFullScreen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPEffects2>();
            let _ = (interface.vtable().SetCore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Destroy)(interface.as_raw());
            let _ = (interface.vtable().NotifyNewMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnWindowMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RenderWindowed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPError>();
            let _ = (interface.vtable().clearErrorQueue)(interface.as_raw());
            let _ = (interface.vtable().errorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().webHelp)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPErrorItem>();
            let _ = (interface.vtable().errorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().remedy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().customUrl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPErrorItem2>();
            let _ = (interface.vtable().condition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPEvents>();
            let _ = (interface.vtable().OpenStateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayStateChange)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AudioLanguageChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusChange)(interface.as_raw());
            let _ = (interface.vtable().ScriptCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NewStream)(interface.as_raw());
            let _ = (interface.vtable().Disconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Buffering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw());
            let _ = (interface.vtable().Warning)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndOfStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PositionChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MarkerHit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DurationUnitChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CdromMediaChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlaylistChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CurrentPlaylistChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPlaylistItemAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MediaChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentMediaItemAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentItemChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaCollectionChange)(interface.as_raw());
            let _ = (interface.vtable().MediaCollectionAttributeStringAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MediaCollectionAttributeStringRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MediaCollectionAttributeStringChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PlaylistCollectionChange)(interface.as_raw());
            let _ = (interface.vtable().PlaylistCollectionPlaylistAdded)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PlaylistCollectionPlaylistRemoved)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PlaylistCollectionPlaylistSetAsDeleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ModeChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MediaError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenPlaylistSwitch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DomainChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SwitchedToPlayerApplication)(interface.as_raw());
            let _ = (interface.vtable().SwitchedToControl)(interface.as_raw());
            let _ = (interface.vtable().PlayerDockedStateChange)(interface.as_raw());
            let _ = (interface.vtable().PlayerReconnect)(interface.as_raw());
            let _ = (interface.vtable().Click)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DoubleClick)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().KeyDown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().KeyPress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeyUp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MouseDown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MouseMove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MouseUp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPEvents2>();
            let _ = (interface.vtable().DeviceConnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceDisconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceStatusChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceSyncStateChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceSyncError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePartnershipComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPEvents3>();
            let _ = (interface.vtable().CdromRipStateChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CdromRipMediaError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CdromBurnStateChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CdromBurnMediaError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CdromBurnError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LibraryConnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LibraryDisconnect)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().FolderScanStateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StringCollectionChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MediaCollectionMediaAdded)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MediaCollectionMediaRemoved)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPEvents4>();
            let _ = (interface.vtable().DeviceEstimation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPFolderMonitorServices>();
            let _ = (interface.vtable().count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scanState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scannedFilesCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addedFilesCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().updateProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startScan)(interface.as_raw());
            let _ = (interface.vtable().stopScan)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPGraphCreation>();
            let _ = (interface.vtable().GraphCreationPreRender)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GraphCreationPostRender)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetGraphCreationFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPLibrary>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mediaCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isIdentical)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPLibrary2>();
            let _ = (interface.vtable().getItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPLibraryServices>();
            let _ = (interface.vtable().getCountByType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getLibraryByType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPLibrarySharingServices>();
            let _ = (interface.vtable().isLibraryShared)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isLibrarySharingEnabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().showLibrarySharing)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPMedia>();
            let _ = (interface.vtable().get_isIdentical)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().sourceURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imageSourceWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imageSourceHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().markerCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getMarkerTime)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getMarkerName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().duration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().durationString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttributeName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getItemInfoByAtom)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().isMemberOf)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().isReadOnlyItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPMedia2>();
            let _ = (interface.vtable().error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPMedia3>();
            let _ = (interface.vtable().getAttributeCountByType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getItemInfoByType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPMediaCollection>();
            let _ = (interface.vtable().add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getAll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getByGenre)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getByAuthor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getByAlbum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getByAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getAttributeStringCollection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getMediaAtom)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setDeleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().isDeleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPMediaCollection2>();
            let _ = (interface.vtable().createQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getPlaylistByQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getStringCollectionByQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getByAttributeAndMediaType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPMediaPluginRegistrar>();
            let _ = (interface.vtable().WMPRegisterPlayerPlugin)(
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
            let _ = (interface.vtable().WMPUnRegisterPlayerPlugin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPMetadataPicture>();
            let _ = (interface.vtable().mimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pictureType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPMetadataText>();
            let _ = (interface.vtable().description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPNetwork>();
            let _ = (interface.vtable().bandWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().recoveredPackets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().sourceProtocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().receivedPackets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lostPackets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().receptionQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bufferingCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bufferingProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bufferingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbufferingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxBitRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bitRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getProxySettings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setProxySettings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getProxyName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setProxyName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getProxyPort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setProxyPort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getProxyExceptionList)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setProxyExceptionList)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getProxyBypassForLocal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setProxyBypassForLocal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().maxBandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxBandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().downloadProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().encodedFrameRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().framesSkipped)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPNodeRealEstate>();
            let _ = (interface.vtable().GetDesiredSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetWindowless)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindowless)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFullScreen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPNodeRealEstateHost>();
            let _ =
                (interface.vtable().OnDesiredSizeChange)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OnFullScreenTransition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPNodeWindowed>();
            let _ = (interface.vtable().SetOwnerWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOwnerWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPNodeWindowedHost>();
            let _ = (interface.vtable().OnWindowMessageFromRenderer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPNodeWindowless>();
            let _ = (interface.vtable().OnDraw)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPWindowMessageSink>();
            let _ = (interface.vtable().OnWindowMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPNodeWindowlessHost>();
            let _ = (interface.vtable().InvalidateRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPPlayer>();
            let _ = (interface.vtable().enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setenabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().enableContextMenu)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetenableContextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuiMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().uiMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPPlayer2>();
            let _ = (interface.vtable().enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setenabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().enableContextMenu)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetenableContextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuiMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().uiMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stretchToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstretchToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().windowlessVideo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwindowlessVideo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPPlayer3>();
            let _ = (interface.vtable().enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setenabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().enableContextMenu)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetenableContextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuiMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().uiMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stretchToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstretchToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().windowlessVideo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwindowlessVideo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPPlayer4>();
            let _ = (interface.vtable().enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setenabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().enableContextMenu)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetenableContextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuiMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().uiMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stretchToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstretchToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().windowlessVideo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwindowlessVideo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isRemote)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playerApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().openPlayer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPPlayerApplication>();
            let _ = (interface.vtable().switchToPlayerApplication)(interface.as_raw());
            let _ = (interface.vtable().switchToControl)(interface.as_raw());
            let _ = (interface.vtable().playerDocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasDisplay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPPlayerServices>();
            let _ = (interface.vtable().activateUIPlugin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setTaskPane)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setTaskPaneURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPPlayerServices2>();
            let _ = (interface.vtable().setBackgroundProcessingPriority)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPPlaylist>();
            let _ = (interface.vtable().count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_attributeName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_isIdentical)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().clear)(interface.as_raw());
            let _ = (interface.vtable().insertItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().appendItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().moveItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPPlaylistArray>();
            let _ = (interface.vtable().count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPPlaylistCollection>();
            let _ = (interface.vtable().newPlaylist)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getAll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setDeleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().isDeleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().importPlaylist)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPPlugin>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdviseWMPServices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnAdviseWMPServices)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPPluginEnable>();
            let _ = (interface.vtable().SetEnable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPPluginUI>();
            let _ = (interface.vtable().SetCore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Destroy)(interface.as_raw());
            let _ =
                (interface.vtable().DisplayPropertyPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPQuery>();
            let _ = (interface.vtable().addCondition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().beginNextGroup)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPRemoteMediaServices>();
            let _ = (interface.vtable().GetServiceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScriptableObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCustomUIMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPRenderConfig>();
            let _ = (interface.vtable().SetinProcOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().inProcOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPServices>();
            let _ = (interface.vtable().GetStreamTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPSettings>();
            let _ = (interface.vtable().get_isAvailable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().autoStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetautoStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().invokeURLs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetinvokeURLs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetplayCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().balance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getMode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setMode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().enableErrorDialogs)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetenableErrorDialogs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPSettings2>();
            let _ =
                (interface.vtable().defaultAudioLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mediaAccessRights)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().requestMediaAccessRights)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPSkinManager>();
            let _ = (interface.vtable().SetVisualStyle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPStringCollection>();
            let _ = (interface.vtable().count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPStringCollection2>();
            let _ = (interface.vtable().isIdentical)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getAttributeCountByType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getItemInfoByType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPSubscriptionService>();
            let _ = (interface.vtable().allowPlay)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().allowCDBurn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().allowPDATransfer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().startBackgroundProcessing)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPSubscriptionService2>();
            let _ = (interface.vtable().stopBackgroundProcessing)(interface.as_raw());
            let _ = (interface.vtable().serviceEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deviceAvailable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().prepareForSync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPSubscriptionServiceCallback>();
            let _ = (interface.vtable().onComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPSyncDevice>();
            let _ = (interface.vtable().friendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().partnershipIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().connected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().syncState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().progress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createPartnership)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deletePartnership)(interface.as_raw());
            let _ = (interface.vtable().start)(interface.as_raw());
            let _ = (interface.vtable().stop)(interface.as_raw());
            let _ = (interface.vtable().showSettings)(interface.as_raw());
            let _ = (interface.vtable().isIdentical)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPSyncDevice2>();
            let _ = (interface.vtable().setItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPSyncDevice3>();
            let _ = (interface.vtable().estimateSyncSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().cancelEstimation)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPSyncServices>();
            let _ = (interface.vtable().deviceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPTranscodePolicy>();
            let _ = (interface.vtable().allowTranscode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPUserEventSink>();
            let _ = (interface.vtable().NotifyUserEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPVideoRenderConfig>();
            let _ =
                (interface.vtable().SetpresenterActivate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXFeed>();
            let _ = (interface.vtable().Xml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LastWriteTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Download)(interface.as_raw());
            let _ = (interface.vtable().AsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().CancelAsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().SyncSetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSyncSetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Interval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalEnclosurePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Items)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MarkAllItemsRead)(interface.as_raw());
            let _ = (interface.vtable().MaxItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadEnclosuresAutomatically)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDownloadEnclosuresAutomatically)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Merge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Link)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastBuildDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PubDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ttl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Language)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Copyright)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWatcher)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnreadItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ItemCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXFeed2>();
            let _ = (interface.vtable().GetItemByEffectiveId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().LastItemDownloadTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Username)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Password)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearCredentials)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXFeedEnclosure>();
            let _ = (interface.vtable().Url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().CancelAsyncDownload)(interface.as_raw());
            let _ = (interface.vtable().DownloadStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadMimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFile)(interface.as_raw());
            let _ = (interface.vtable().SetFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXFeedEvents>();
            let _ = (interface.vtable().Error)(interface.as_raw());
            let _ = (interface.vtable().FeedDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedRenamed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedUrlChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedMoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedDownloading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedDownloadCompleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedItemCountChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXFeedFolder>();
            let _ = (interface.vtable().Feeds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Subfolders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSubfolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsSubfolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSubfolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWatcher)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().TotalUnreadItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalItemCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXFeedFolderEvents>();
            let _ = (interface.vtable().Error)(interface.as_raw());
            let _ = (interface.vtable().FolderAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FolderDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FolderRenamed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FolderMovedFrom)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FolderMovedTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FolderItemCountChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedRenamed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedUrlChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedMovedFrom)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedMovedTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedDownloading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeedDownloadCompleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FeedItemCountChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXFeedItem>();
            let _ = (interface.vtable().Xml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Link)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Guid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PubDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Comments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Author)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enclosure)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsRead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsRead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().DownloadUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDownloadTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXFeedItem2>();
            let _ = (interface.vtable().EffectiveId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXFeedsEnum>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXFeedsManager>();
            let _ = (interface.vtable().RootFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsSubscribed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeedByUrl)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExistsFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteFeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackgroundSync)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().BackgroundSyncStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsyncSyncAll)(interface.as_raw());
            let _ = (interface.vtable().Normalize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ItemCountLimit)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        818,
        "every cataloged Windows.Win32.Media.MediaPlayer COM method and required base vtable slot was dispatched"
    );
}
