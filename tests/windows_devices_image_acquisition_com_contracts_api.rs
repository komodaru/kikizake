#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Devices::ImageAcquisition::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IEnumWIA_DEV_CAPS,
    IEnumWIA_DEV_INFO,
    IEnumWIA_FORMAT_INFO,
    IEnumWiaItem,
    IEnumWiaItem2,
    IWiaAppErrorHandler,
    IWiaDataCallback,
    IWiaDataTransfer,
    IWiaDevMgr,
    IWiaDevMgr2,
    IWiaDrvItem,
    IWiaErrorHandler,
    IWiaEventCallback,
    IWiaImageFilter,
    IWiaItem,
    IWiaItem2,
    IWiaItemExtras,
    IWiaLog,
    IWiaLogEx,
    IWiaMiniDrv,
    IWiaMiniDrvCallBack,
    IWiaMiniDrvTransferCallback,
    IWiaNotifyDevMgr,
    IWiaPreview,
    IWiaPropertyStorage,
    IWiaSegmentationFilter,
    IWiaTransfer,
    IWiaTransferCallback,
    IWiaUIExtension,
    IWiaUIExtension2,
    IWiaVideo
)]
#[derive(Default)]
struct ImageAcquisitionContractMock {
    invocations: AtomicUsize,
}

impl ImageAcquisitionContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IEnumWIA_DEV_CAPS_Impl for ImageAcquisitionContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut WIA_DEV_CAP,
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
    fn Clone(&self) -> windows_core::Result<IEnumWIA_DEV_CAPS> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumWIA_DEV_INFO_Impl for ImageAcquisitionContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: windows_core::OutRef<'_, IWiaPropertyStorage>,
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
    fn Clone(&self) -> windows_core::Result<IEnumWIA_DEV_INFO> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumWIA_FORMAT_INFO_Impl for ImageAcquisitionContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut WIA_FORMAT_INFO,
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
    fn Clone(&self) -> windows_core::Result<IEnumWIA_FORMAT_INFO> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumWiaItem_Impl for ImageAcquisitionContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppiwiaitem: windows_core::OutRef<'_, IWiaItem>,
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
    fn Clone(&self) -> windows_core::Result<IEnumWiaItem> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumWiaItem2_Impl for ImageAcquisitionContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppiwiaitem2: windows_core::OutRef<'_, IWiaItem2>,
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
    fn Clone(&self) -> windows_core::Result<IEnumWiaItem2> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWiaAppErrorHandler_Impl for ImageAcquisitionContractMock_Impl {
    fn GetWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn ReportStatus(
        &self,
        lflags: i32,
        pwiaitem2: windows_core::Ref<'_, IWiaItem2>,
        hrstatus: windows_core::HRESULT,
        lpercentcomplete: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaDataCallback_Impl for ImageAcquisitionContractMock_Impl {
    fn BandedDataCallback(
        &self,
        lmessage: i32,
        lstatus: i32,
        lpercentcomplete: i32,
        loffset: i32,
        llength: i32,
        lreserved: i32,
        lreslength: i32,
        pbbuffer: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaDataTransfer_Impl for ImageAcquisitionContractMock_Impl {
    fn idtGetData(
        &self,
        pmedium: *mut windows::Win32::System::Com::STGMEDIUM,
        piwiadatacallback: windows_core::Ref<'_, IWiaDataCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn idtGetBandedData(
        &self,
        pwiadatatransinfo: *mut WIA_DATA_TRANSFER_INFO,
        piwiadatacallback: windows_core::Ref<'_, IWiaDataCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn idtQueryGetData(&self, pfe: *const WIA_FORMAT_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn idtEnumWIA_FORMAT_INFO(&self) -> windows_core::Result<IEnumWIA_FORMAT_INFO> {
        self.not_implemented()
    }
    fn idtGetExtendedTransferInfo(
        &self,
        pextendedtransferinfo: *mut WIA_EXTENDED_TRANSFER_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaDevMgr_Impl for ImageAcquisitionContractMock_Impl {
    fn EnumDeviceInfo(&self, lflag: i32) -> windows_core::Result<IEnumWIA_DEV_INFO> {
        self.not_implemented()
    }
    fn CreateDevice(&self, bstrdeviceid: &windows_core::BSTR) -> windows_core::Result<IWiaItem> {
        self.not_implemented()
    }
    fn SelectDeviceDlg(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        ldevicetype: i32,
        lflags: i32,
        pbstrdeviceid: *mut windows_core::BSTR,
        ppitemroot: windows_core::OutRef<'_, IWiaItem>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectDeviceDlgID(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        ldevicetype: i32,
        lflags: i32,
        pbstrdeviceid: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImageDlg(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        ldevicetype: i32,
        lflags: i32,
        lintent: i32,
        pitemroot: windows_core::Ref<'_, IWiaItem>,
        bstrfilename: &windows_core::BSTR,
        pguidformat: *mut windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterEventCallbackProgram(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
        peventguid: *const windows_core::GUID,
        bstrcommandline: &windows_core::BSTR,
        bstrname: &windows_core::BSTR,
        bstrdescription: &windows_core::BSTR,
        bstricon: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterEventCallbackInterface(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
        peventguid: *const windows_core::GUID,
        piwiaeventcallback: windows_core::Ref<'_, IWiaEventCallback>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn RegisterEventCallbackCLSID(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
        peventguid: *const windows_core::GUID,
        pclsid: *const windows_core::GUID,
        bstrname: &windows_core::BSTR,
        bstrdescription: &windows_core::BSTR,
        bstricon: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDeviceDlg(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        lflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaDevMgr2_Impl for ImageAcquisitionContractMock_Impl {
    fn EnumDeviceInfo(&self, lflags: i32) -> windows_core::Result<IEnumWIA_DEV_INFO> {
        self.not_implemented()
    }
    fn CreateDevice(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
    ) -> windows_core::Result<IWiaItem2> {
        self.not_implemented()
    }
    fn SelectDeviceDlg(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        ldevicetype: i32,
        lflags: i32,
        pbstrdeviceid: *mut windows_core::BSTR,
        ppitemroot: windows_core::OutRef<'_, IWiaItem2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectDeviceDlgID(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        ldevicetype: i32,
        lflags: i32,
        pbstrdeviceid: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterEventCallbackInterface(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
        peventguid: *const windows_core::GUID,
        piwiaeventcallback: windows_core::Ref<'_, IWiaEventCallback>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn RegisterEventCallbackProgram(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
        peventguid: *const windows_core::GUID,
        bstrfullappname: &windows_core::BSTR,
        bstrcommandlinearg: &windows_core::BSTR,
        bstrname: &windows_core::BSTR,
        bstrdescription: &windows_core::BSTR,
        bstricon: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterEventCallbackCLSID(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
        peventguid: *const windows_core::GUID,
        pclsid: *const windows_core::GUID,
        bstrname: &windows_core::BSTR,
        bstrdescription: &windows_core::BSTR,
        bstricon: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImageDlg(
        &self,
        lflags: i32,
        bstrdeviceid: &windows_core::BSTR,
        hwndparent: windows::Win32::Foundation::HWND,
        bstrfoldername: &windows_core::BSTR,
        bstrfilename: &windows_core::BSTR,
        plnumfiles: *mut i32,
        ppbstrfilepaths: *mut *mut windows_core::BSTR,
        ppitem: windows_core::OutRef<'_, IWiaItem2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaDrvItem_Impl for ImageAcquisitionContractMock_Impl {
    fn GetItemFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetDeviceSpecContext(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetFullItemName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetItemName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AddItemToFolder(
        &self,
        __midl__iwiadrvitem0004: windows_core::Ref<'_, IWiaDrvItem>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlinkItemTree(&self, __midl__iwiadrvitem0005: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItemFromFolder(&self, __midl__iwiadrvitem0006: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindItemByName(
        &self,
        __midl__iwiadrvitem0007: i32,
        __midl__iwiadrvitem0008: &windows_core::BSTR,
    ) -> windows_core::Result<IWiaDrvItem> {
        self.not_implemented()
    }
    fn FindChildItemByName(
        &self,
        __midl__iwiadrvitem0010: &windows_core::BSTR,
    ) -> windows_core::Result<IWiaDrvItem> {
        self.not_implemented()
    }
    fn GetParentItem(&self) -> windows_core::Result<IWiaDrvItem> {
        self.not_implemented()
    }
    fn GetFirstChildItem(&self) -> windows_core::Result<IWiaDrvItem> {
        self.not_implemented()
    }
    fn GetNextSiblingItem(&self) -> windows_core::Result<IWiaDrvItem> {
        self.not_implemented()
    }
    fn DumpItemData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IWiaErrorHandler_Impl for ImageAcquisitionContractMock_Impl {
    fn ReportStatus(
        &self,
        lflags: i32,
        hwndparent: windows::Win32::Foundation::HWND,
        pwiaitem2: windows_core::Ref<'_, IWiaItem2>,
        hrstatus: windows_core::HRESULT,
        lpercentcomplete: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatusDescription(
        &self,
        lflags: i32,
        pwiaitem2: windows_core::Ref<'_, IWiaItem2>,
        hrstatus: windows_core::HRESULT,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IWiaEventCallback_Impl for ImageAcquisitionContractMock_Impl {
    fn ImageEventCallback(
        &self,
        peventguid: *const windows_core::GUID,
        bstreventdescription: &windows_core::BSTR,
        bstrdeviceid: &windows_core::BSTR,
        bstrdevicedescription: &windows_core::BSTR,
        dwdevicetype: u32,
        bstrfullitemname: &windows_core::BSTR,
        puleventtype: *mut u32,
        ulreserved: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaImageFilter_Impl for ImageAcquisitionContractMock_Impl {
    fn InitializeFilter(
        &self,
        pwiaitem2: windows_core::Ref<'_, IWiaItem2>,
        pwiatransfercallback: windows_core::Ref<'_, IWiaTransferCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNewCallback(
        &self,
        pwiatransfercallback: windows_core::Ref<'_, IWiaTransferCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FilterPreviewImage(
        &self,
        lflags: i32,
        pwiachilditem2: windows_core::Ref<'_, IWiaItem2>,
        inputimageextents: &windows::Win32::Foundation::RECT,
        pinputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyProperties(
        &self,
        pwiapropertystorage: windows_core::Ref<'_, IWiaPropertyStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaItem_Impl for ImageAcquisitionContractMock_Impl {
    fn GetItemType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AnalyzeItem(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumChildItems(&self) -> windows_core::Result<IEnumWiaItem> {
        self.not_implemented()
    }
    fn DeleteItem(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateChildItem(
        &self,
        lflags: i32,
        bstritemname: &windows_core::BSTR,
        bstrfullitemname: &windows_core::BSTR,
    ) -> windows_core::Result<IWiaItem> {
        self.not_implemented()
    }
    fn EnumRegisterEventInfo(
        &self,
        lflags: i32,
        peventguid: *const windows_core::GUID,
    ) -> windows_core::Result<IEnumWIA_DEV_CAPS> {
        self.not_implemented()
    }
    fn FindItemByName(
        &self,
        lflags: i32,
        bstrfullitemname: &windows_core::BSTR,
    ) -> windows_core::Result<IWiaItem> {
        self.not_implemented()
    }
    fn DeviceDlg(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        lflags: i32,
        lintent: i32,
        plitemcount: *mut i32,
        ppiwiaitem: *mut *mut Option<IWiaItem>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceCommand(
        &self,
        lflags: i32,
        pcmdguid: *const windows_core::GUID,
        piwiaitem: windows_core::OutRef<'_, IWiaItem>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRootItem(&self) -> windows_core::Result<IWiaItem> {
        self.not_implemented()
    }
    fn EnumDeviceCapabilities(&self, lflags: i32) -> windows_core::Result<IEnumWIA_DEV_CAPS> {
        self.not_implemented()
    }
    fn DumpItemData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DumpDrvItemData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DumpTreeItemData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Diagnostic(&self, ulsize: u32, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaItem2_Impl for ImageAcquisitionContractMock_Impl {
    fn CreateChildItem(
        &self,
        litemflags: i32,
        lcreationflags: i32,
        bstritemname: &windows_core::BSTR,
    ) -> windows_core::Result<IWiaItem2> {
        self.not_implemented()
    }
    fn DeleteItem(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumChildItems(
        &self,
        pcategoryguid: *const windows_core::GUID,
    ) -> windows_core::Result<IEnumWiaItem2> {
        self.not_implemented()
    }
    fn FindItemByName(
        &self,
        lflags: i32,
        bstrfullitemname: &windows_core::BSTR,
    ) -> windows_core::Result<IWiaItem2> {
        self.not_implemented()
    }
    fn GetItemCategory(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetItemType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceDlg(
        &self,
        lflags: i32,
        hwndparent: windows::Win32::Foundation::HWND,
        bstrfoldername: &windows_core::BSTR,
        bstrfilename: &windows_core::BSTR,
        plnumfiles: *mut i32,
        ppbstrfilepaths: *mut *mut windows_core::BSTR,
        ppitem: windows_core::OutRef<'_, IWiaItem2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceCommand(
        &self,
        lflags: i32,
        pcmdguid: *const windows_core::GUID,
        ppiwiaitem2: windows_core::OutRef<'_, IWiaItem2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumDeviceCapabilities(&self, lflags: i32) -> windows_core::Result<IEnumWIA_DEV_CAPS> {
        self.not_implemented()
    }
    fn CheckExtension(
        &self,
        lflags: i32,
        bstrname: &windows_core::BSTR,
        riidextensioninterface: *const windows_core::GUID,
        pbextensionexists: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtension(
        &self,
        lflags: i32,
        bstrname: &windows_core::BSTR,
        riidextensioninterface: *const windows_core::GUID,
        ppout: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParentItem(&self) -> windows_core::Result<IWiaItem2> {
        self.not_implemented()
    }
    fn GetRootItem(&self) -> windows_core::Result<IWiaItem2> {
        self.not_implemented()
    }
    fn GetPreviewComponent(&self, lflags: i32) -> windows_core::Result<IWiaPreview> {
        self.not_implemented()
    }
    fn EnumRegisterEventInfo(
        &self,
        lflags: i32,
        peventguid: *const windows_core::GUID,
    ) -> windows_core::Result<IEnumWIA_DEV_CAPS> {
        self.not_implemented()
    }
    fn Diagnostic(&self, ulsize: u32, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaItemExtras_Impl for ImageAcquisitionContractMock_Impl {
    fn GetExtendedErrorInfo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Escape(
        &self,
        dwescapecode: u32,
        lpindata: *const u8,
        cbindatasize: u32,
        poutdata: *mut u8,
        dwoutdatasize: u32,
        pdwactualdatasize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelPendingIO(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaLog_Impl for ImageAcquisitionContractMock_Impl {
    fn InitializeLog(&self, hinstance: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn hResult(&self, hresult: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Log(
        &self,
        lflags: i32,
        lresid: i32,
        ldetail: i32,
        bstrtext: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaLogEx_Impl for ImageAcquisitionContractMock_Impl {
    fn InitializeLogEx(&self, hinstance: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn hResult(&self, hresult: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Log(
        &self,
        lflags: i32,
        lresid: i32,
        ldetail: i32,
        bstrtext: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn hResultEx(
        &self,
        lmethodid: i32,
        hresult: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogEx(
        &self,
        lmethodid: i32,
        lflags: i32,
        lresid: i32,
        ldetail: i32,
        bstrtext: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaMiniDrv_Impl for ImageAcquisitionContractMock_Impl {
    fn drvInitializeWia(
        &self,
        __midl__iwiaminidrv0000: *const u8,
        __midl__iwiaminidrv0001: i32,
        __midl__iwiaminidrv0002: &windows_core::BSTR,
        __midl__iwiaminidrv0003: &windows_core::BSTR,
        __midl__iwiaminidrv0004: windows_core::Ref<'_, windows_core::IUnknown>,
        __midl__iwiaminidrv0005: windows_core::Ref<'_, windows_core::IUnknown>,
        __midl__iwiaminidrv0006: windows_core::OutRef<'_, IWiaDrvItem>,
        __midl__iwiaminidrv0007: windows_core::OutRef<'_, windows_core::IUnknown>,
        __midl__iwiaminidrv0008: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvAcquireItemData(
        &self,
        __midl__iwiaminidrv0009: *const u8,
        __midl__iwiaminidrv0010: i32,
        __midl__iwiaminidrv0011: *mut MINIDRV_TRANSFER_CONTEXT,
        __midl__iwiaminidrv0012: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvInitItemProperties(
        &self,
        __midl__iwiaminidrv0013: *const u8,
        __midl__iwiaminidrv0014: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvValidateItemProperties(
        &self,
        __midl__iwiaminidrv0016: *const u8,
        __midl__iwiaminidrv0017: i32,
        __midl__iwiaminidrv0018: u32,
        __midl__iwiaminidrv0019: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvWriteItemProperties(
        &self,
        __midl__iwiaminidrv0021: *const u8,
        __midl__iwiaminidrv0022: i32,
        __midl__iwiaminidrv0023: *const MINIDRV_TRANSFER_CONTEXT,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvReadItemProperties(
        &self,
        __midl__iwiaminidrv0025: *const u8,
        __midl__iwiaminidrv0026: i32,
        __midl__iwiaminidrv0027: u32,
        __midl__iwiaminidrv0028: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvLockWiaDevice(
        &self,
        __midl__iwiaminidrv0030: *const u8,
        __midl__iwiaminidrv0031: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvUnLockWiaDevice(
        &self,
        __midl__iwiaminidrv0033: *const u8,
        __midl__iwiaminidrv0034: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvAnalyzeItem(
        &self,
        __midl__iwiaminidrv0036: *const u8,
        __midl__iwiaminidrv0037: i32,
        __midl__iwiaminidrv0038: *const i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvGetDeviceErrorStr(
        &self,
        __midl__iwiaminidrv0039: i32,
        __midl__iwiaminidrv0040: i32,
        __midl__iwiaminidrv0041: *mut windows_core::PWSTR,
        __midl__iwiaminidrv0042: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvDeviceCommand(
        &self,
        __midl__iwiaminidrv0043: *const u8,
        __midl__iwiaminidrv0044: i32,
        __midl__iwiaminidrv0045: *const windows_core::GUID,
        __midl__iwiaminidrv0046: windows_core::OutRef<'_, IWiaDrvItem>,
        __midl__iwiaminidrv0047: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvGetCapabilities(
        &self,
        __midl__iwiaminidrv0048: *const u8,
        __midl__iwiaminidrv0049: i32,
        __midl__iwiaminidrv0050: *mut i32,
        __midl__iwiaminidrv0051: *mut *mut WIA_DEV_CAP_DRV,
        __midl__iwiaminidrv0052: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvDeleteItem(
        &self,
        __midl__iwiaminidrv0053: *const u8,
        __midl__iwiaminidrv0054: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvFreeDrvItemContext(
        &self,
        __midl__iwiaminidrv0056: i32,
        __midl__iwiaminidrv0057: *const u8,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn drvGetWiaFormatInfo(
        &self,
        __midl__iwiaminidrv0059: *const u8,
        __midl__iwiaminidrv0060: i32,
        __midl__iwiaminidrv0061: *mut i32,
        __midl__iwiaminidrv0062: *mut *mut WIA_FORMAT_INFO,
        __midl__iwiaminidrv0063: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvNotifyPnpEvent(
        &self,
        peventguid: *const windows_core::GUID,
        bstrdeviceid: &windows_core::BSTR,
        ulreserved: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn drvUnInitializeWia(&self, __midl__iwiaminidrv0064: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaMiniDrvCallBack_Impl for ImageAcquisitionContractMock_Impl {
    fn MiniDrvCallback(
        &self,
        lreason: i32,
        lstatus: i32,
        lpercentcomplete: i32,
        loffset: i32,
        llength: i32,
        ptranctx: *const MINIDRV_TRANSFER_CONTEXT,
        lreserved: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaMiniDrvTransferCallback_Impl for ImageAcquisitionContractMock_Impl {
    fn GetNextStream(
        &self,
        lflags: i32,
        bstritemname: &windows_core::BSTR,
        bstrfullitemname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SendMessage(
        &self,
        lflags: i32,
        pwiatransferparams: *const WiaTransferParams,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaNotifyDevMgr_Impl for ImageAcquisitionContractMock_Impl {
    fn NewDeviceArrival(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaPreview_Impl for ImageAcquisitionContractMock_Impl {
    fn GetNewPreview(
        &self,
        lflags: i32,
        pwiaitem2: windows_core::Ref<'_, IWiaItem2>,
        pwiatransfercallback: windows_core::Ref<'_, IWiaTransferCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdatePreview(
        &self,
        lflags: i32,
        pchildwiaitem2: windows_core::Ref<'_, IWiaItem2>,
        pwiatransfercallback: windows_core::Ref<'_, IWiaTransferCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetectRegions(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaPropertyStorage_Impl for ImageAcquisitionContractMock_Impl {
    fn ReadMultiple(
        &self,
        cpspec: u32,
        rgpspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC,
        rgpropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteMultiple(
        &self,
        cpspec: u32,
        rgpspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC,
        rgpropvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT,
        propidnamefirst: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMultiple(
        &self,
        cpspec: u32,
        rgpspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPropertyNames(
        &self,
        cpropid: u32,
        rgpropid: *const u32,
        rglpwstrname: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePropertyNames(
        &self,
        cpropid: u32,
        rgpropid: *const u32,
        rglpwstrname: *const windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePropertyNames(&self, cpropid: u32, rgpropid: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self, grfcommitflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Revert(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enum(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IEnumSTATPROPSTG>
    {
        self.not_implemented()
    }
    fn SetTimes(
        &self,
        pctime: *const windows::Win32::Foundation::FILETIME,
        patime: *const windows::Win32::Foundation::FILETIME,
        pmtime: *const windows::Win32::Foundation::FILETIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClass(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stat(
        &self,
        pstatpsstg: *mut windows::Win32::System::Com::StructuredStorage::STATPROPSETSTG,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyAttributes(
        &self,
        cpspec: u32,
        rgpspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC,
        rgflags: *mut u32,
        rgpropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPropertyStream(
        &self,
        pcompatibilityid: *mut windows_core::GUID,
        ppistream: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropertyStream(
        &self,
        pcompatibilityid: *mut windows_core::GUID,
        pistream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaSegmentationFilter_Impl for ImageAcquisitionContractMock_Impl {
    fn DetectRegions(
        &self,
        lflags: i32,
        pinputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        pwiaitem2: windows_core::Ref<'_, IWiaItem2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaTransfer_Impl for ImageAcquisitionContractMock_Impl {
    fn Download(
        &self,
        lflags: i32,
        piwiatransfercallback: windows_core::Ref<'_, IWiaTransferCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Upload(
        &self,
        lflags: i32,
        psource: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        piwiatransfercallback: windows_core::Ref<'_, IWiaTransferCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumWIA_FORMAT_INFO(&self) -> windows_core::Result<IEnumWIA_FORMAT_INFO> {
        self.not_implemented()
    }
}

impl IWiaTransferCallback_Impl for ImageAcquisitionContractMock_Impl {
    fn TransferCallback(
        &self,
        lflags: i32,
        pwiatransferparams: *const WiaTransferParams,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextStream(
        &self,
        lflags: i32,
        bstritemname: &windows_core::BSTR,
        bstrfullitemname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IWiaUIExtension_Impl for ImageAcquisitionContractMock_Impl {
    fn DeviceDialog(&self, pdevicedialogdata: *const DEVICEDIALOGDATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceIcon(
        &self,
        bstrdeviceid: &windows_core::BSTR,
        phicon: *mut windows::Win32::UI::WindowsAndMessaging::HICON,
        nsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceBitmapLogo(
        &self,
        bstrdeviceid: &windows_core::BSTR,
        phbitmap: *mut windows::Win32::Graphics::Gdi::HBITMAP,
        nmaxwidth: u32,
        nmaxheight: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaUIExtension2_Impl for ImageAcquisitionContractMock_Impl {
    fn DeviceDialog(
        &self,
        pdevicedialogdata: *const DEVICEDIALOGDATA2,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceIcon(
        &self,
        bstrdeviceid: &windows_core::BSTR,
        phicon: *mut windows::Win32::UI::WindowsAndMessaging::HICON,
        nsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWiaVideo_Impl for ImageAcquisitionContractMock_Impl {
    fn PreviewVisible(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetPreviewVisible(&self, bpreviewvisible: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImagesDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetImagesDirectory(
        &self,
        bstrimagedirectory: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoByWiaDevID(
        &self,
        bstrwiadeviceid: &windows_core::BSTR,
        hwndparent: windows::Win32::Foundation::HWND,
        bstretchtofitparent: windows_core::BOOL,
        bautobeginplayback: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoByDevNum(
        &self,
        uidevicenumber: u32,
        hwndparent: windows::Win32::Foundation::HWND,
        bstretchtofitparent: windows_core::BOOL,
        bautobeginplayback: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoByName(
        &self,
        bstrfriendlyname: &windows_core::BSTR,
        hwndparent: windows::Win32::Foundation::HWND,
        bstretchtofitparent: windows_core::BOOL,
        bautobeginplayback: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyVideo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Play(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TakePicture(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ResizeVideo(&self, bstretchtofitparent: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentState(&self) -> windows_core::Result<WIAVIDEO_STATE> {
        self.not_implemented()
    }
}

#[test]
fn image_acquisition_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ImageAcquisitionContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IEnumWIA_DEV_CAPS>();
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
            let interface = object.as_interface::<IEnumWIA_DEV_INFO>();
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
            let interface = object.as_interface::<IEnumWIA_FORMAT_INFO>();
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
            let interface = object.as_interface::<IEnumWiaItem>();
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
            let interface = object.as_interface::<IEnumWiaItem2>();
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
            let interface = object.as_interface::<IWiaAppErrorHandler>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaDataCallback>();
            let _ = (interface.vtable().BandedDataCallback)(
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
            let interface = object.as_interface::<IWiaDataTransfer>();
            let _ = (interface.vtable().idtGetData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().idtGetBandedData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().idtQueryGetData)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().idtEnumWIA_FORMAT_INFO)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().idtGetExtendedTransferInfo)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaDevMgr>();
            let _ = (interface.vtable().EnumDeviceInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SelectDeviceDlg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SelectDeviceDlgID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetImageDlg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterEventCallbackProgram)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterEventCallbackInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterEventCallbackCLSID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddDeviceDlg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaDevMgr2>();
            let _ = (interface.vtable().EnumDeviceInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SelectDeviceDlg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SelectDeviceDlgID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterEventCallbackInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterEventCallbackProgram)(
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
            let _ = (interface.vtable().RegisterEventCallbackCLSID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetImageDlg)(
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
            let interface = object.as_interface::<IWiaDrvItem>();
            let _ = (interface.vtable().GetItemFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDeviceSpecContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFullItemName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddItemToFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnlinkItemTree)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RemoveItemFromFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindChildItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetParentItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFirstChildItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextSiblingItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DumpItemData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWiaErrorHandler>();
            let _ = (interface.vtable().ReportStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatusDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaEventCallback>();
            let _ = (interface.vtable().ImageEventCallback)(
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
            let interface = object.as_interface::<IWiaImageFilter>();
            let _ = (interface.vtable().InitializeFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNewCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilterPreviewImage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ApplyProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWiaItem>();
            let _ = (interface.vtable().GetItemType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AnalyzeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumChildItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateChildItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumRegisterEventInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceDlg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRootItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDeviceCapabilities)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DumpItemData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DumpDrvItemData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DumpTreeItemData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Diagnostic)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaItem2>();
            let _ = (interface.vtable().CreateChildItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumChildItems)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetItemCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceDlg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumDeviceCapabilities)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CheckExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetParentItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRootItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreviewComponent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumRegisterEventInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Diagnostic)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaItemExtras>();
            let _ =
                (interface.vtable().GetExtendedErrorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Escape)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelPendingIO)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWiaLog>();
            let _ = (interface.vtable().InitializeLog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Log)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaLogEx>();
            let _ = (interface.vtable().InitializeLogEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Log)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().hResultEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LogEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaMiniDrv>();
            let _ = (interface.vtable().drvInitializeWia)(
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
            let _ = (interface.vtable().drvAcquireItemData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvInitItemProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvValidateItemProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvWriteItemProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvReadItemProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvLockWiaDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvUnLockWiaDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvAnalyzeItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvGetDeviceErrorStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvDeviceCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvGetCapabilities)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvDeleteItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvFreeDrvItemContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvGetWiaFormatInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvNotifyPnpEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().drvUnInitializeWia)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWiaMiniDrvCallBack>();
            let _ = (interface.vtable().MiniDrvCallback)(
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
            let interface = object.as_interface::<IWiaMiniDrvTransferCallback>();
            let _ = (interface.vtable().GetNextStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaNotifyDevMgr>();
            let _ = (interface.vtable().NewDeviceArrival)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWiaPreview>();
            let _ = (interface.vtable().GetNewPreview)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UpdatePreview)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DetectRegions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWiaPropertyStorage>();
            let _ = (interface.vtable().ReadMultiple)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteMultiple)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteMultiple)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadPropertyNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WritePropertyNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeletePropertyNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().Enum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPropertyStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaSegmentationFilter>();
            let _ = (interface.vtable().DetectRegions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaTransfer>();
            let _ = (interface.vtable().Download)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Upload)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ =
                (interface.vtable().EnumWIA_FORMAT_INFO)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWiaTransferCallback>();
            let _ = (interface.vtable().TransferCallback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNextStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaUIExtension>();
            let _ = (interface.vtable().DeviceDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceIcon)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDeviceBitmapLogo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaUIExtension2>();
            let _ = (interface.vtable().DeviceDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceIcon)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWiaVideo>();
            let _ = (interface.vtable().PreviewVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreviewVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImagesDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImagesDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateVideoByWiaDevID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateVideoByDevNum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateVideoByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DestroyVideo)(interface.as_raw());
            let _ = (interface.vtable().Play)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().TakePicture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResizeVideo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentState)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        178,
        "every cataloged Windows.Win32.Devices.ImageAcquisition COM method and required base vtable slot was dispatched"
    );
}
