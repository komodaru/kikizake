#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Storage::Imapi::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    DDiscFormat2DataEvents,
    IDispatch,
    DDiscFormat2EraseEvents,
    DDiscFormat2RawCDEvents,
    DDiscFormat2TrackAtOnceEvents,
    DDiscMaster2Events,
    DFileSystemImageEvents,
    DFileSystemImageImportEvents,
    DWriteEngine2Events,
    IBlockRange,
    IBlockRangeList,
    IBootOptions,
    IBurnVerification,
    IDiscFormat2,
    IDiscFormat2Data,
    IDiscFormat2DataEventArgs,
    IWriteEngine2EventArgs,
    IDiscFormat2Erase,
    IDiscFormat2RawCD,
    IDiscFormat2RawCDEventArgs,
    IDiscFormat2TrackAtOnce,
    IDiscFormat2TrackAtOnceEventArgs,
    IDiscMaster,
    IDiscMaster2,
    IDiscMasterProgressEvents,
    IDiscRecorder,
    IDiscRecorder2,
    IDiscRecorder2Ex,
    IEnumDiscMasterFormats,
    IEnumDiscRecorders,
    IEnumFsiItems,
    IEnumProgressItems,
    IFileSystemImage,
    IFileSystemImage2,
    IFileSystemImage3,
    IFileSystemImageResult,
    IFileSystemImageResult2,
    IFsiDirectoryItem,
    IFsiItem,
    IFsiDirectoryItem2,
    IFsiFileItem,
    IFsiFileItem2,
    IFsiNamedStreams,
    IIsoImageManager,
    IJolietDiscMaster,
    IMultisession,
    IMultisessionRandomWrite,
    IMultisessionSequential,
    IMultisessionSequential2,
    IProgressItem,
    IProgressItems,
    IRawCDImageCreator,
    IRawCDImageTrackInfo,
    IRedbookDiscMaster,
    IStreamConcatenate,
    IStream,
    ISequentialStream,
    IStreamInterleave,
    IStreamPseudoRandomBased,
    IWriteEngine2,
    IWriteSpeedDescriptor
)]
#[derive(Default)]
struct ImapiContractMock {
    invocations: AtomicUsize,
}

impl ImapiContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(ImapiContractMock_Impl);
impl_com_contract_istream!(ImapiContractMock_Impl);
impl_com_contract_isequentialstream!(ImapiContractMock_Impl);

impl DDiscFormat2DataEvents_Impl for ImapiContractMock_Impl {
    fn Update(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        progress: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DDiscFormat2EraseEvents_Impl for ImapiContractMock_Impl {
    fn Update(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        elapsedseconds: i32,
        estimatedtotalseconds: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DDiscFormat2RawCDEvents_Impl for ImapiContractMock_Impl {
    fn Update(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        progress: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DDiscFormat2TrackAtOnceEvents_Impl for ImapiContractMock_Impl {
    fn Update(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        progress: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DDiscMaster2Events_Impl for ImapiContractMock_Impl {
    fn NotifyDeviceAdded(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        uniqueid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyDeviceRemoved(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        uniqueid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DFileSystemImageEvents_Impl for ImapiContractMock_Impl {
    fn Update(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        currentfile: &windows_core::BSTR,
        copiedsectors: i32,
        totalsectors: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DFileSystemImageImportEvents_Impl for ImapiContractMock_Impl {
    fn UpdateImport(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        filesystem: FsiFileSystems,
        currentitem: &windows_core::BSTR,
        importeddirectoryitems: i32,
        totaldirectoryitems: i32,
        importedfileitems: i32,
        totalfileitems: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DWriteEngine2Events_Impl for ImapiContractMock_Impl {
    fn Update(
        &self,
        object: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        progress: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBlockRange_Impl for ImapiContractMock_Impl {
    fn StartLba(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EndLba(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IBlockRangeList_Impl for ImapiContractMock_Impl {
    fn BlockRanges(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IBootOptions_Impl for ImapiContractMock_Impl {
    fn BootImage(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn Manufacturer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetManufacturer(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlatformId(&self) -> windows_core::Result<PlatformId> {
        self.not_implemented()
    }
    fn SetPlatformId(&self, newval: PlatformId) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Emulation(&self) -> windows_core::Result<EmulationType> {
        self.not_implemented()
    }
    fn SetEmulation(&self, newval: EmulationType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AssignBootImage(
        &self,
        newval: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBurnVerification_Impl for ImapiContractMock_Impl {
    fn SetBurnVerificationLevel(
        &self,
        value: IMAPI_BURN_VERIFICATION_LEVEL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BurnVerificationLevel(&self) -> windows_core::Result<IMAPI_BURN_VERIFICATION_LEVEL> {
        self.not_implemented()
    }
}

impl IDiscFormat2_Impl for ImapiContractMock_Impl {
    fn IsRecorderSupported(
        &self,
        recorder: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsCurrentMediaSupported(
        &self,
        recorder: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MediaPhysicallyBlank(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MediaHeuristicallyBlank(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SupportedMediaTypes(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IDiscFormat2Data_Impl for ImapiContractMock_Impl {
    fn SetRecorder(
        &self,
        value: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recorder(&self) -> windows_core::Result<IDiscRecorder2> {
        self.not_implemented()
    }
    fn SetBufferUnderrunFreeDisabled(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BufferUnderrunFreeDisabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPostgapAlreadyInImage(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostgapAlreadyInImage(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CurrentMediaStatus(&self) -> windows_core::Result<IMAPI_FORMAT2_DATA_MEDIA_STATE> {
        self.not_implemented()
    }
    fn WriteProtectStatus(&self) -> windows_core::Result<IMAPI_MEDIA_WRITE_PROTECT_STATE> {
        self.not_implemented()
    }
    fn TotalSectorsOnMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FreeSectorsOnMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NextWritableAddress(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StartAddressOfPreviousSession(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastWrittenAddressOfPreviousSession(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetForceMediaToBeClosed(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForceMediaToBeClosed(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDisableConsumerDvdCompatibilityMode(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableConsumerDvdCompatibilityMode(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CurrentPhysicalMediaType(&self) -> windows_core::Result<IMAPI_MEDIA_PHYSICAL_TYPE> {
        self.not_implemented()
    }
    fn SetClientName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RequestedWriteSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RequestedRotationTypeIsPureCAV(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CurrentWriteSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentRotationTypeIsPureCAV(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SupportedWriteSpeeds(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SupportedWriteSpeedDescriptors(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetForceOverwrite(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForceOverwrite(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MultisessionInterfaces(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn Write(
        &self,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelWrite(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWriteSpeed(
        &self,
        requestedsectorspersecond: i32,
        rotationtypeispurecav: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDiscFormat2DataEventArgs_Impl for ImapiContractMock_Impl {
    fn ElapsedTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RemainingTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentAction(&self) -> windows_core::Result<IMAPI_FORMAT2_DATA_WRITE_ACTION> {
        self.not_implemented()
    }
}

impl IWriteEngine2EventArgs_Impl for ImapiContractMock_Impl {
    fn StartLba(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SectorCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastReadLba(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastWrittenLba(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalSystemBuffer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UsedSystemBuffer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FreeSystemBuffer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDiscFormat2Erase_Impl for ImapiContractMock_Impl {
    fn SetRecorder(
        &self,
        value: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recorder(&self) -> windows_core::Result<IDiscRecorder2> {
        self.not_implemented()
    }
    fn SetFullErase(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FullErase(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CurrentPhysicalMediaType(&self) -> windows_core::Result<IMAPI_MEDIA_PHYSICAL_TYPE> {
        self.not_implemented()
    }
    fn SetClientName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EraseMedia(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDiscFormat2RawCD_Impl for ImapiContractMock_Impl {
    fn PrepareMedia(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteMedia(
        &self,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteMedia2(
        &self,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        streamleadinsectors: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelWrite(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseMedia(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWriteSpeed(
        &self,
        requestedsectorspersecond: i32,
        rotationtypeispurecav: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecorder(
        &self,
        value: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recorder(&self) -> windows_core::Result<IDiscRecorder2> {
        self.not_implemented()
    }
    fn SetBufferUnderrunFreeDisabled(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BufferUnderrunFreeDisabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn StartOfNextSession(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastPossibleStartOfLeadout(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentPhysicalMediaType(&self) -> windows_core::Result<IMAPI_MEDIA_PHYSICAL_TYPE> {
        self.not_implemented()
    }
    fn SupportedSectorTypes(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetRequestedSectorType(
        &self,
        value: IMAPI_FORMAT2_RAW_CD_DATA_SECTOR_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestedSectorType(&self) -> windows_core::Result<IMAPI_FORMAT2_RAW_CD_DATA_SECTOR_TYPE> {
        self.not_implemented()
    }
    fn SetClientName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RequestedWriteSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RequestedRotationTypeIsPureCAV(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CurrentWriteSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentRotationTypeIsPureCAV(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SupportedWriteSpeeds(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SupportedWriteSpeedDescriptors(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IDiscFormat2RawCDEventArgs_Impl for ImapiContractMock_Impl {
    fn CurrentAction(&self) -> windows_core::Result<IMAPI_FORMAT2_RAW_CD_WRITE_ACTION> {
        self.not_implemented()
    }
    fn ElapsedTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RemainingTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDiscFormat2TrackAtOnce_Impl for ImapiContractMock_Impl {
    fn PrepareMedia(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAudioTrack(
        &self,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAddTrack(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseMedia(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWriteSpeed(
        &self,
        requestedsectorspersecond: i32,
        rotationtypeispurecav: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecorder(
        &self,
        value: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recorder(&self) -> windows_core::Result<IDiscRecorder2> {
        self.not_implemented()
    }
    fn SetBufferUnderrunFreeDisabled(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BufferUnderrunFreeDisabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn NumberOfExistingTracks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalSectorsOnMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FreeSectorsOnMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UsedSectorsOnMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDoNotFinalizeMedia(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoNotFinalizeMedia(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ExpectedTableOfContents(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CurrentPhysicalMediaType(&self) -> windows_core::Result<IMAPI_MEDIA_PHYSICAL_TYPE> {
        self.not_implemented()
    }
    fn SetClientName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RequestedWriteSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RequestedRotationTypeIsPureCAV(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CurrentWriteSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentRotationTypeIsPureCAV(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SupportedWriteSpeeds(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SupportedWriteSpeedDescriptors(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IDiscFormat2TrackAtOnceEventArgs_Impl for ImapiContractMock_Impl {
    fn CurrentTrackNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentAction(&self) -> windows_core::Result<IMAPI_FORMAT2_TAO_WRITE_ACTION> {
        self.not_implemented()
    }
    fn ElapsedTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RemainingTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDiscMaster_Impl for ImapiContractMock_Impl {
    fn Open(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumDiscMasterFormats(&self) -> windows_core::Result<IEnumDiscMasterFormats> {
        self.not_implemented()
    }
    fn GetActiveDiscMasterFormat(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetActiveDiscMasterFormat(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumDiscRecorders(&self) -> windows_core::Result<IEnumDiscRecorders> {
        self.not_implemented()
    }
    fn GetActiveDiscRecorder(&self) -> windows_core::Result<IDiscRecorder> {
        self.not_implemented()
    }
    fn SetActiveDiscRecorder(
        &self,
        precorder: windows_core::Ref<'_, IDiscRecorder>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearFormatContent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProgressAdvise(
        &self,
        pevents: windows_core::Ref<'_, IDiscMasterProgressEvents>,
    ) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn ProgressUnadvise(&self, vcookie: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecordDisc(&self, bsimulate: u8, bejectafterburn: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDiscMaster2_Impl for ImapiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsSupportedEnvironment(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IDiscMasterProgressEvents_Impl for ImapiContractMock_Impl {
    fn QueryCancel(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn NotifyPnPActivity(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyAddProgress(
        &self,
        ncompletedsteps: i32,
        ntotalsteps: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyBlockProgress(&self, ncompleted: i32, ntotal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyTrackProgress(
        &self,
        ncurrenttrack: i32,
        ntotaltracks: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyPreparingBurn(&self, nestimatedseconds: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyClosingDisc(&self, nestimatedseconds: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyBurnComplete(&self, status: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyEraseComplete(&self, status: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDiscRecorder_Impl for ImapiContractMock_Impl {
    fn Init(
        &self,
        pbyuniqueid: *const u8,
        nulidsize: u32,
        nuldrivenumber: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecorderGUID(
        &self,
        pbyuniqueid: *mut u8,
        ulbuffersize: u32,
        pulreturnsizerequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecorderType(&self) -> windows_core::Result<RECORDER_TYPES> {
        self.not_implemented()
    }
    fn GetDisplayNames(
        &self,
        pbstrvendorid: *mut windows_core::BSTR,
        pbstrproductid: *mut windows_core::BSTR,
        pbstrrevision: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBasePnPID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRecorderProperties(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IPropertyStorage>
    {
        self.not_implemented()
    }
    fn SetRecorderProperties(
        &self,
        ppropstg: windows_core::Ref<
            '_,
            windows::Win32::System::Com::StructuredStorage::IPropertyStorage,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecorderState(&self) -> windows_core::Result<DISC_RECORDER_STATE_FLAGS> {
        self.not_implemented()
    }
    fn OpenExclusive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryMediaType(
        &self,
        fmediatype: *mut MEDIA_TYPES,
        fmediaflags: *mut MEDIA_FLAGS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryMediaInfo(
        &self,
        pbsessions: *mut u8,
        pblasttrack: *mut u8,
        ulstartaddress: *mut u32,
        ulnextwritable: *mut u32,
        ulfreeblocks: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Eject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Erase(&self, bfullerase: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDiscRecorder2_Impl for ImapiContractMock_Impl {
    fn EjectMedia(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseTray(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AcquireExclusiveAccess(
        &self,
        force: windows::Win32::Foundation::VARIANT_BOOL,
        __midl__idiscrecorder20000: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseExclusiveAccess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableMcn(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableMcn(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDiscRecorder(
        &self,
        recorderuniqueid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActiveDiscRecorder(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VendorId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProductId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProductRevision(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VolumeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VolumePathNames(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn DeviceCanLoadMedia(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn LegacyDeviceNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SupportedFeaturePages(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CurrentFeaturePages(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SupportedProfiles(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CurrentProfiles(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SupportedModePages(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn ExclusiveAccessOwner(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDiscRecorder2Ex_Impl for ImapiContractMock_Impl {
    fn SendCommandNoData(
        &self,
        cdb: *const u8,
        cdbsize: u32,
        sensebuffer: *mut u8,
        timeout: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendCommandSendDataToDevice(
        &self,
        cdb: *const u8,
        cdbsize: u32,
        sensebuffer: *mut u8,
        timeout: u32,
        buffer: *const u8,
        buffersize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendCommandGetDataFromDevice(
        &self,
        cdb: *const u8,
        cdbsize: u32,
        sensebuffer: *mut u8,
        timeout: u32,
        buffer: *mut u8,
        buffersize: u32,
        bufferfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadDvdStructure(
        &self,
        format: u32,
        address: u32,
        layer: u32,
        agid: u32,
        data: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendDvdStructure(
        &self,
        format: u32,
        data: *const u8,
        count: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdapterDescriptor(
        &self,
        data: *mut *mut u8,
        bytesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceDescriptor(
        &self,
        data: *mut *mut u8,
        bytesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDiscInformation(
        &self,
        discinformation: *mut *mut u8,
        bytesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTrackInformation(
        &self,
        address: u32,
        addresstype: IMAPI_READ_TRACK_ADDRESS_TYPE,
        trackinformation: *mut *mut u8,
        bytesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFeaturePage(
        &self,
        requestedfeature: IMAPI_FEATURE_PAGE_TYPE,
        currentfeatureonly: bool,
        featuredata: *mut *mut u8,
        bytesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModePage(
        &self,
        requestedmodepage: IMAPI_MODE_PAGE_TYPE,
        requesttype: IMAPI_MODE_PAGE_REQUEST_TYPE,
        modepagedata: *mut *mut u8,
        bytesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetModePage(
        &self,
        requesttype: IMAPI_MODE_PAGE_REQUEST_TYPE,
        data: *const u8,
        bytesize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedFeaturePages(
        &self,
        currentfeatureonly: bool,
        featuredata: *mut *mut IMAPI_FEATURE_PAGE_TYPE,
        bytesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedProfiles(
        &self,
        currentonly: bool,
        profiletypes: *mut *mut IMAPI_PROFILE_TYPE,
        validprofiles: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedModePages(
        &self,
        requesttype: IMAPI_MODE_PAGE_REQUEST_TYPE,
        modepagetypes: *mut *mut IMAPI_MODE_PAGE_TYPE,
        validpages: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetByteAlignmentMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMaximumNonPageAlignedTransferSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMaximumPageAlignedTransferSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumDiscMasterFormats_Impl for ImapiContractMock_Impl {
    fn Next(
        &self,
        cformats: u32,
        lpiidformatid: *mut windows_core::GUID,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cformats: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumDiscMasterFormats> {
        self.not_implemented()
    }
}

impl IEnumDiscRecorders_Impl for ImapiContractMock_Impl {
    fn Next(
        &self,
        crecorders: u32,
        pprecorder: *mut Option<IDiscRecorder>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, crecorders: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumDiscRecorders> {
        self.not_implemented()
    }
}

impl IEnumFsiItems_Impl for ImapiContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut Option<IFsiItem>,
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
    fn Clone(&self) -> windows_core::Result<IEnumFsiItems> {
        self.not_implemented()
    }
}

impl IEnumProgressItems_Impl for ImapiContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut Option<IProgressItem>,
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
    fn Clone(&self) -> windows_core::Result<IEnumProgressItems> {
        self.not_implemented()
    }
}

impl IFileSystemImage_Impl for ImapiContractMock_Impl {
    fn Root(&self) -> windows_core::Result<IFsiDirectoryItem> {
        self.not_implemented()
    }
    fn SessionStartBlock(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSessionStartBlock(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeMediaBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFreeMediaBlocks(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMaxMediaBlocksFromDevice(
        &self,
        discrecorder: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UsedBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VolumeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetVolumeName(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportedVolumeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BootImageOptions(&self) -> windows_core::Result<IBootOptions> {
        self.not_implemented()
    }
    fn SetBootImageOptions(
        &self,
        newval: windows_core::Ref<'_, IBootOptions>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DirectoryCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn WorkingDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetWorkingDirectory(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangePoint(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StrictFileSystemCompliance(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetStrictFileSystemCompliance(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseRestrictedCharacterSet(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseRestrictedCharacterSet(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileSystemsToCreate(&self) -> windows_core::Result<FsiFileSystems> {
        self.not_implemented()
    }
    fn SetFileSystemsToCreate(&self, newval: FsiFileSystems) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileSystemsSupported(&self) -> windows_core::Result<FsiFileSystems> {
        self.not_implemented()
    }
    fn SetUDFRevision(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UDFRevision(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UDFRevisionsSupported(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn ChooseImageDefaults(
        &self,
        discrecorder: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChooseImageDefaultsForMediaType(
        &self,
        value: IMAPI_MEDIA_PHYSICAL_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetISO9660InterchangeLevel(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ISO9660InterchangeLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ISO9660InterchangeLevelsSupported(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CreateResultImage(&self) -> windows_core::Result<IFileSystemImageResult> {
        self.not_implemented()
    }
    fn Exists(&self, fullpath: &windows_core::BSTR) -> windows_core::Result<FsiItemType> {
        self.not_implemented()
    }
    fn CalculateDiscIdentifier(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IdentifyFileSystemsOnDisc(
        &self,
        discrecorder: windows_core::Ref<'_, IDiscRecorder2>,
    ) -> windows_core::Result<FsiFileSystems> {
        self.not_implemented()
    }
    fn GetDefaultFileSystemForImport(
        &self,
        filesystems: FsiFileSystems,
    ) -> windows_core::Result<FsiFileSystems> {
        self.not_implemented()
    }
    fn ImportFileSystem(&self) -> windows_core::Result<FsiFileSystems> {
        self.not_implemented()
    }
    fn ImportSpecificFileSystem(
        &self,
        filesystemtouse: FsiFileSystems,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RollbackToChangePoint(&self, changepoint: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockInChangePoint(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDirectoryItem(
        &self,
        name: &windows_core::BSTR,
    ) -> windows_core::Result<IFsiDirectoryItem> {
        self.not_implemented()
    }
    fn CreateFileItem(&self, name: &windows_core::BSTR) -> windows_core::Result<IFsiFileItem> {
        self.not_implemented()
    }
    fn VolumeNameUDF(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VolumeNameJoliet(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VolumeNameISO9660(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn StageFiles(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetStageFiles(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MultisessionInterfaces(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetMultisessionInterfaces(
        &self,
        newval: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileSystemImage2_Impl for ImapiContractMock_Impl {
    fn BootImageOptionsArray(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetBootImageOptionsArray(
        &self,
        newval: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileSystemImage3_Impl for ImapiContractMock_Impl {
    fn CreateRedundantUdfMetadataFiles(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetCreateRedundantUdfMetadataFiles(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProbeSpecificFileSystem(
        &self,
        filesystemtoprobe: FsiFileSystems,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IFileSystemImageResult_Impl for ImapiContractMock_Impl {
    fn ImageStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn ProgressItems(&self) -> windows_core::Result<IProgressItems> {
        self.not_implemented()
    }
    fn TotalBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BlockSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DiscId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IFileSystemImageResult2_Impl for ImapiContractMock_Impl {
    fn ModifiedBlocks(&self) -> windows_core::Result<IBlockRangeList> {
        self.not_implemented()
    }
}

impl IFsiDirectoryItem_Impl for ImapiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, path: &windows_core::BSTR) -> windows_core::Result<IFsiItem> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EnumFsiItems(&self) -> windows_core::Result<IEnumFsiItems> {
        self.not_implemented()
    }
    fn AddDirectory(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFile(
        &self,
        path: &windows_core::BSTR,
        filedata: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTree(
        &self,
        sourcedirectory: &windows_core::BSTR,
        includebasedirectory: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(&self, item: windows_core::Ref<'_, IFsiItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTree(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsiItem_Impl for ImapiContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FullPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreationTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetCreationTime(&self, newval: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastAccessedTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLastAccessedTime(&self, newval: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastModifiedTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLastModifiedTime(&self, newval: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsHidden(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsHidden(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileSystemName(
        &self,
        filesystem: FsiFileSystems,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FileSystemPath(
        &self,
        filesystem: FsiFileSystems,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IFsiDirectoryItem2_Impl for ImapiContractMock_Impl {
    fn AddTreeWithNamedStreams(
        &self,
        sourcedirectory: &windows_core::BSTR,
        includebasedirectory: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsiFileItem_Impl for ImapiContractMock_Impl {
    fn DataSize(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn DataSize32BitLow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DataSize32BitHigh(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Data(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetData(
        &self,
        newval: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsiFileItem2_Impl for ImapiContractMock_Impl {
    fn FsiNamedStreams(&self) -> windows_core::Result<IFsiNamedStreams> {
        self.not_implemented()
    }
    fn IsNamedStream(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn AddStream(
        &self,
        name: &windows_core::BSTR,
        streamdata: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStream(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRealTime(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsRealTime(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsiNamedStreams_Impl for ImapiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, index: i32) -> windows_core::Result<IFsiFileItem2> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EnumNamedStreams(&self) -> windows_core::Result<IEnumFsiItems> {
        self.not_implemented()
    }
}

impl IIsoImageManager_Impl for ImapiContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Stream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetPath(&self, val: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStream(
        &self,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Validate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IJolietDiscMaster_Impl for ImapiContractMock_Impl {
    fn GetTotalDataBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetUsedDataBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetDataBlockSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AddData(
        &self,
        pstorage: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>,
        lfileoverwrite: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetJolietProperties(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IPropertyStorage>
    {
        self.not_implemented()
    }
    fn SetJolietProperties(
        &self,
        ppropstg: windows_core::Ref<
            '_,
            windows::Win32::System::Com::StructuredStorage::IPropertyStorage,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMultisession_Impl for ImapiContractMock_Impl {
    fn IsSupportedOnCurrentMediaState(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetInUse(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InUse(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ImportRecorder(&self) -> windows_core::Result<IDiscRecorder2> {
        self.not_implemented()
    }
}

impl IMultisessionRandomWrite_Impl for ImapiContractMock_Impl {
    fn WriteUnitSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastWrittenAddress(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalSectorsOnMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMultisessionSequential_Impl for ImapiContractMock_Impl {
    fn IsFirstDataSession(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn StartAddressOfPreviousSession(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastWrittenAddressOfPreviousSession(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NextWritableAddress(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FreeSectorsOnMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMultisessionSequential2_Impl for ImapiContractMock_Impl {
    fn WriteUnitSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IProgressItem_Impl for ImapiContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FirstBlock(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn LastBlock(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn BlockCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IProgressItems_Impl for ImapiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, index: i32) -> windows_core::Result<IProgressItem> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ProgressItemFromBlock(&self, block: u32) -> windows_core::Result<IProgressItem> {
        self.not_implemented()
    }
    fn ProgressItemFromDescription(
        &self,
        description: &windows_core::BSTR,
    ) -> windows_core::Result<IProgressItem> {
        self.not_implemented()
    }
    fn EnumProgressItems(&self) -> windows_core::Result<IEnumProgressItems> {
        self.not_implemented()
    }
}

impl IRawCDImageCreator_Impl for ImapiContractMock_Impl {
    fn CreateResultImage(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn AddTrack(
        &self,
        datatype: IMAPI_CD_SECTOR_TYPE,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AddSpecialPregap(
        &self,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSubcodeRWGenerator(
        &self,
        subcode: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetResultingImageType(
        &self,
        value: IMAPI_FORMAT2_RAW_CD_DATA_SECTOR_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResultingImageType(&self) -> windows_core::Result<IMAPI_FORMAT2_RAW_CD_DATA_SECTOR_TYPE> {
        self.not_implemented()
    }
    fn StartOfLeadout(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStartOfLeadoutLimit(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartOfLeadoutLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDisableGaplessAudio(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableGaplessAudio(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMediaCatalogNumber(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaCatalogNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetStartingTrackNumber(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartingTrackNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_TrackInfo(&self, trackindex: i32) -> windows_core::Result<IRawCDImageTrackInfo> {
        self.not_implemented()
    }
    fn NumberOfExistingTracks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastUsedUserSectorInImage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ExpectedTableOfContents(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IRawCDImageTrackInfo_Impl for ImapiContractMock_Impl {
    fn StartingLba(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SectorCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TrackNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SectorType(&self) -> windows_core::Result<IMAPI_CD_SECTOR_TYPE> {
        self.not_implemented()
    }
    fn ISRC(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetISRC(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DigitalAudioCopySetting(&self) -> windows_core::Result<IMAPI_CD_TRACK_DIGITAL_COPY_SETTING> {
        self.not_implemented()
    }
    fn SetDigitalAudioCopySetting(
        &self,
        value: IMAPI_CD_TRACK_DIGITAL_COPY_SETTING,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioHasPreemphasis(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAudioHasPreemphasis(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TrackIndexes(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn AddTrackIndex(&self, lbaoffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearTrackIndex(&self, lbaoffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRedbookDiscMaster_Impl for ImapiContractMock_Impl {
    fn GetTotalAudioTracks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetTotalAudioBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetUsedAudioBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetAvailableAudioTrackBlocks(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetAudioBlockSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CreateAudioTrack(&self, nblocks: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAudioTrackBlocks(&self, pby: *const u8, cb: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseAudioTrack(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamConcatenate_Impl for ImapiContractMock_Impl {
    fn Initialize(
        &self,
        stream1: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        stream2: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Initialize2(
        &self,
        streams: *const Option<windows::Win32::System::Com::IStream>,
        streamcount: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append2(
        &self,
        streams: *const Option<windows::Win32::System::Com::IStream>,
        streamcount: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamInterleave_Impl for ImapiContractMock_Impl {
    fn Initialize(
        &self,
        streams: *const Option<windows::Win32::System::Com::IStream>,
        interleavesizes: *const u32,
        streamcount: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamPseudoRandomBased_Impl for ImapiContractMock_Impl {
    fn SetSeed(&self, value: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seed(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn put_ExtendedSeed(&self, values: *const u32, ecount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ExtendedSeed(
        &self,
        values: *mut *mut u32,
        ecount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWriteEngine2_Impl for ImapiContractMock_Impl {
    fn WriteSection(
        &self,
        data: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        startingblockaddress: i32,
        numberofblocks: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelWrite(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecorder(
        &self,
        value: windows_core::Ref<'_, IDiscRecorder2Ex>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recorder(&self) -> windows_core::Result<IDiscRecorder2Ex> {
        self.not_implemented()
    }
    fn SetUseStreamingWrite12(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseStreamingWrite12(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetStartingSectorsPerSecond(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartingSectorsPerSecond(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEndingSectorsPerSecond(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndingSectorsPerSecond(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBytesPerSector(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BytesPerSector(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn WriteInProgress(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IWriteSpeedDescriptor_Impl for ImapiContractMock_Impl {
    fn MediaType(&self) -> windows_core::Result<IMAPI_MEDIA_PHYSICAL_TYPE> {
        self.not_implemented()
    }
    fn RotationTypeIsPureCAV(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn WriteSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

#[test]
fn imapi_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ImapiContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<DDiscFormat2DataEvents>();
            let _ = (interface.vtable().Update)(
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
            let interface = object.as_interface::<DDiscFormat2EraseEvents>();
            let _ = (interface.vtable().Update)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<DDiscFormat2RawCDEvents>();
            let _ = (interface.vtable().Update)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<DDiscFormat2TrackAtOnceEvents>();
            let _ = (interface.vtable().Update)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<DDiscMaster2Events>();
            let _ = (interface.vtable().NotifyDeviceAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NotifyDeviceRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<DFileSystemImageEvents>();
            let _ = (interface.vtable().Update)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<DFileSystemImageImportEvents>();
            let _ = (interface.vtable().UpdateImport)(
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
            let interface = object.as_interface::<DWriteEngine2Events>();
            let _ = (interface.vtable().Update)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBlockRange>();
            let _ = (interface.vtable().StartLba)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndLba)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBlockRangeList>();
            let _ = (interface.vtable().BlockRanges)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBootOptions>();
            let _ = (interface.vtable().BootImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Manufacturer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetManufacturer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlatformId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlatformId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Emulation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEmulation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AssignBootImage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBurnVerification>();
            let _ = (interface.vtable().SetBurnVerificationLevel)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().BurnVerificationLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscFormat2>();
            let _ = (interface.vtable().IsRecorderSupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsCurrentMediaSupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().MediaPhysicallyBlank)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaHeuristicallyBlank)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportedMediaTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscFormat2Data>();
            let _ = (interface.vtable().SetRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferUnderrunFreeDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BufferUnderrunFreeDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPostgapAlreadyInImage)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().PostgapAlreadyInImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentMediaStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteProtectStatus)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TotalSectorsOnMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeSectorsOnMedia)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().NextWritableAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartAddressOfPreviousSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().LastWrittenAddressOfPreviousSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetForceMediaToBeClosed)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ForceMediaToBeClosed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisableConsumerDvdCompatibilityMode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DisableConsumerDvdCompatibilityMode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentPhysicalMediaType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClientName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RequestedWriteSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestedRotationTypeIsPureCAV)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentWriteSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRotationTypeIsPureCAV)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportedWriteSpeeds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedWriteSpeedDescriptors)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetForceOverwrite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForceOverwrite)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MultisessionInterfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelWrite)(interface.as_raw());
            let _ = (interface.vtable().SetWriteSpeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDiscFormat2DataEventArgs>();
            let _ = (interface.vtable().ElapsedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemainingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWriteEngine2EventArgs>();
            let _ = (interface.vtable().StartLba)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SectorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastReadLba)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastWrittenLba)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalSystemBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UsedSystemBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeSystemBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscFormat2Erase>();
            let _ = (interface.vtable().SetRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFullErase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FullErase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPhysicalMediaType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClientName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EraseMedia)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDiscFormat2RawCD>();
            let _ = (interface.vtable().PrepareMedia)(interface.as_raw());
            let _ = (interface.vtable().WriteMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteMedia2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelWrite)(interface.as_raw());
            let _ = (interface.vtable().ReleaseMedia)(interface.as_raw());
            let _ = (interface.vtable().SetWriteSpeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferUnderrunFreeDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BufferUnderrunFreeDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().StartOfNextSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastPossibleStartOfLeadout)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentPhysicalMediaType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportedSectorTypes)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRequestedSectorType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RequestedSectorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RequestedWriteSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestedRotationTypeIsPureCAV)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentWriteSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRotationTypeIsPureCAV)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportedWriteSpeeds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedWriteSpeedDescriptors)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDiscFormat2RawCDEventArgs>();
            let _ = (interface.vtable().CurrentAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElapsedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemainingTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscFormat2TrackAtOnce>();
            let _ = (interface.vtable().PrepareMedia)(interface.as_raw());
            let _ = (interface.vtable().AddAudioTrack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelAddTrack)(interface.as_raw());
            let _ = (interface.vtable().ReleaseMedia)(interface.as_raw());
            let _ = (interface.vtable().SetWriteSpeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferUnderrunFreeDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BufferUnderrunFreeDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().NumberOfExistingTracks)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TotalSectorsOnMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeSectorsOnMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UsedSectorsOnMedia)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDoNotFinalizeMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoNotFinalizeMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExpectedTableOfContents)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentPhysicalMediaType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClientName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RequestedWriteSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestedRotationTypeIsPureCAV)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentWriteSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRotationTypeIsPureCAV)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportedWriteSpeeds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedWriteSpeedDescriptors)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDiscFormat2TrackAtOnceEventArgs>();
            let _ = (interface.vtable().CurrentTrackNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElapsedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemainingTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscMaster>();
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ =
                (interface.vtable().EnumDiscMasterFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActiveDiscMasterFormat)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetActiveDiscMasterFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumDiscRecorders)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetActiveDiscRecorder)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetActiveDiscRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearFormatContent)(interface.as_raw());
            let _ = (interface.vtable().ProgressAdvise)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProgressUnadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordDisc)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDiscMaster2>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsSupportedEnvironment)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscMasterProgressEvents>();
            let _ = (interface.vtable().QueryCancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyPnPActivity)(interface.as_raw());
            let _ = (interface.vtable().NotifyAddProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NotifyBlockProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NotifyTrackProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().NotifyPreparingBurn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyClosingDisc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyBurnComplete)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().NotifyEraseComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscRecorder>();
            let _ = (interface.vtable().Init)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRecorderGUID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRecorderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBasePnPID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetRecorderProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRecorderProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecorderState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenExclusive)(interface.as_raw());
            let _ = (interface.vtable().QueryMediaType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryMediaInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Eject)(interface.as_raw());
            let _ = (interface.vtable().Erase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDiscRecorder2>();
            let _ = (interface.vtable().EjectMedia)(interface.as_raw());
            let _ = (interface.vtable().CloseTray)(interface.as_raw());
            let _ = (interface.vtable().AcquireExclusiveAccess)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReleaseExclusiveAccess)(interface.as_raw());
            let _ = (interface.vtable().DisableMcn)(interface.as_raw());
            let _ = (interface.vtable().EnableMcn)(interface.as_raw());
            let _ =
                (interface.vtable().InitializeDiscRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActiveDiscRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VendorId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProductId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProductRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumePathNames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceCanLoadMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LegacyDeviceNumber)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SupportedFeaturePages)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CurrentFeaturePages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedProfiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentProfiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedModePages)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ExclusiveAccessOwner)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiscRecorder2Ex>();
            let _ = (interface.vtable().SendCommandNoData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendCommandSendDataToDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendCommandGetDataFromDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadDvdStructure)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendDvdStructure)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAdapterDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDeviceDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDiscInformation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTrackInformation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeaturePage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetModePage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetModePage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSupportedFeaturePages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSupportedProfiles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSupportedModePages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetByteAlignmentMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaximumNonPageAlignedTransferSize)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaximumPageAlignedTransferSize)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnumDiscMasterFormats>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDiscRecorders>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumFsiItems>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumProgressItems>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSystemImage>();
            let _ = (interface.vtable().Root)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionStartBlock)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSessionStartBlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeMediaBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFreeMediaBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxMediaBlocksFromDevice)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UsedBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolumeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImportedVolumeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BootImageOptions)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetBootImageOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DirectoryCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WorkingDirectory)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangePoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StrictFileSystemCompliance)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStrictFileSystemCompliance)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UseRestrictedCharacterSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetUseRestrictedCharacterSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().FileSystemsToCreate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetFileSystemsToCreate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().FileSystemsSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUDFRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UDFRevision)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UDFRevisionsSupported)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ChooseImageDefaults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChooseImageDefaultsForMediaType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetISO9660InterchangeLevel)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ISO9660InterchangeLevel)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ISO9660InterchangeLevelsSupported)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateResultImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Exists)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CalculateDiscIdentifier)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IdentifyFileSystemsOnDisc)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDefaultFileSystemForImport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportFileSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImportSpecificFileSystem)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RollbackToChangePoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockInChangePoint)(interface.as_raw());
            let _ = (interface.vtable().CreateDirectoryItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFileItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().VolumeNameUDF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeNameJoliet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeNameISO9660)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StageFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStageFiles)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MultisessionInterfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMultisessionInterfaces)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFileSystemImage2>();
            let _ =
                (interface.vtable().BootImageOptionsArray)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBootImageOptionsArray)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFileSystemImage3>();
            let _ = (interface.vtable().CreateRedundantUdfMetadataFiles)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCreateRedundantUdfMetadataFiles)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ProbeSpecificFileSystem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFileSystemImageResult>();
            let _ = (interface.vtable().ImageStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProgressItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlockSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSystemImageResult2>();
            let _ = (interface.vtable().ModifiedBlocks)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsiDirectoryItem>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumFsiItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTree)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTree)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsiItem>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FullPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreationTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCreationTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastAccessedTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLastAccessedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastModifiedTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLastModifiedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileSystemName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FileSystemPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsiDirectoryItem2>();
            let _ = (interface.vtable().AddTreeWithNamedStreams)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsiFileItem>();
            let _ = (interface.vtable().DataSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataSize32BitLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataSize32BitHigh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsiFileItem2>();
            let _ = (interface.vtable().FsiNamedStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsNamedStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRealTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsRealTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsiNamedStreams>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumNamedStreams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsoImageManager>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Validate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IJolietDiscMaster>();
            let _ = (interface.vtable().GetTotalDataBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUsedDataBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataBlockSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetJolietProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetJolietProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultisession>();
            let _ = (interface.vtable().IsSupportedOnCurrentMediaState)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetInUse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InUse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImportRecorder)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultisessionRandomWrite>();
            let _ = (interface.vtable().WriteUnitSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastWrittenAddress)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TotalSectorsOnMedia)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultisessionSequential>();
            let _ = (interface.vtable().IsFirstDataSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartAddressOfPreviousSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().LastWrittenAddressOfPreviousSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().NextWritableAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeSectorsOnMedia)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultisessionSequential2>();
            let _ = (interface.vtable().WriteUnitSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProgressItem>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirstBlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastBlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlockCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProgressItems>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProgressItemFromBlock)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProgressItemFromDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumProgressItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawCDImageCreator>();
            let _ = (interface.vtable().CreateResultImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTrack)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddSpecialPregap)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AddSubcodeRWGenerator)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetResultingImageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultingImageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartOfLeadout)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStartOfLeadoutLimit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().StartOfLeadoutLimit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDisableGaplessAudio)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DisableGaplessAudio)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMediaCatalogNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaCatalogNumber)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStartingTrackNumber)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().StartingTrackNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_TrackInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().NumberOfExistingTracks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastUsedUserSectorInImage)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ExpectedTableOfContents)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRawCDImageTrackInfo>();
            let _ = (interface.vtable().StartingLba)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SectorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrackNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SectorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ISRC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetISRC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DigitalAudioCopySetting)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDigitalAudioCopySetting)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AudioHasPreemphasis)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAudioHasPreemphasis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrackIndexes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTrackIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearTrackIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRedbookDiscMaster>();
            let _ =
                (interface.vtable().GetTotalAudioTracks)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetTotalAudioBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUsedAudioBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableAudioTrackBlocks)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAudioBlockSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateAudioTrack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAudioTrackBlocks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CloseAudioTrack)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IStreamConcatenate>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Initialize2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Append2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IStream>();
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().LockRegion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnlockRegion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Stat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISequentialStream>();
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Write)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IStreamInterleave>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IStreamPseudoRandomBased>();
            let _ = (interface.vtable().SetSeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Seed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_ExtendedSeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ExtendedSeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWriteEngine2>();
            let _ = (interface.vtable().WriteSection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelWrite)(interface.as_raw());
            let _ = (interface.vtable().SetRecorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recorder)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUseStreamingWrite12)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UseStreamingWrite12)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartingSectorsPerSecond)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().StartingSectorsPerSecond)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEndingSectorsPerSecond)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EndingSectorsPerSecond)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBytesPerSector)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BytesPerSector)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteInProgress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWriteSpeedDescriptor>();
            let _ = (interface.vtable().MediaType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RotationTypeIsPureCAV)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteSpeed)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        443,
        "every cataloged Windows.Win32.Storage.Imapi COM method and required base vtable slot was dispatched"
    );
}
