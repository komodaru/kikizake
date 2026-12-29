#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::NetworkManagement::MobileBroadband::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IMbnConnection,
    IMbnConnectionContext,
    IMbnConnectionContextEvents,
    IMbnConnectionEvents,
    IMbnConnectionManager,
    IMbnConnectionManagerEvents,
    IMbnConnectionProfile,
    IMbnConnectionProfileEvents,
    IMbnConnectionProfileManager,
    IMbnConnectionProfileManagerEvents,
    IMbnDeviceService,
    IMbnDeviceServiceStateEvents,
    IMbnDeviceServicesContext,
    IMbnDeviceServicesEvents,
    IMbnDeviceServicesManager,
    IMbnInterface,
    IMbnInterfaceEvents,
    IMbnInterfaceManager,
    IMbnInterfaceManagerEvents,
    IMbnMultiCarrier,
    IMbnMultiCarrierEvents,
    IMbnPin,
    IMbnPinEvents,
    IMbnPinManager,
    IMbnPinManagerEvents,
    IMbnRadio,
    IMbnRadioEvents,
    IMbnRegistration,
    IMbnRegistrationEvents,
    IMbnServiceActivation,
    IMbnServiceActivationEvents,
    IMbnSignal,
    IMbnSignalEvents,
    IMbnSms,
    IMbnSmsConfiguration,
    IMbnSmsEvents,
    IMbnSmsReadMsgPdu,
    IMbnSmsReadMsgTextCdma,
    IMbnSubscriberInformation,
    IMbnVendorSpecificEvents,
    IMbnVendorSpecificOperation
)]
#[derive(Default)]
struct MobileBroadbandContractMock {
    invocations: AtomicUsize,
}

impl MobileBroadbandContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IMbnConnection_Impl for MobileBroadbandContractMock_Impl {
    fn ConnectionID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InterfaceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Connect(
        &self,
        connectionmode: MBN_CONNECTION_MODE,
        strprofile: &windows_core::PCWSTR,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetConnectionState(
        &self,
        connectionstate: *mut MBN_ACTIVATION_STATE,
        profilename: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVoiceCallState(&self) -> windows_core::Result<MBN_VOICE_CALL_STATE> {
        self.not_implemented()
    }
    fn GetActivationNetworkError(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnConnectionContext_Impl for MobileBroadbandContractMock_Impl {
    fn GetProvisionedContexts(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetProvisionedContext(
        &self,
        provisionedcontexts: &MBN_CONTEXT,
        providerid: &windows_core::PCWSTR,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnConnectionContextEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnProvisionedContextListChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnConnectionContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetProvisionedContextComplete(
        &self,
        newinterface: windows_core::Ref<'_, IMbnConnectionContext>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnConnectionEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnConnectComplete(
        &self,
        newconnection: windows_core::Ref<'_, IMbnConnection>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDisconnectComplete(
        &self,
        newconnection: windows_core::Ref<'_, IMbnConnection>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnConnectStateChange(
        &self,
        newconnection: windows_core::Ref<'_, IMbnConnection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnVoiceCallStateChange(
        &self,
        newconnection: windows_core::Ref<'_, IMbnConnection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnConnectionManager_Impl for MobileBroadbandContractMock_Impl {
    fn GetConnection(
        &self,
        connectionid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMbnConnection> {
        self.not_implemented()
    }
    fn GetConnections(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IMbnConnectionManagerEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnConnectionArrival(
        &self,
        newconnection: windows_core::Ref<'_, IMbnConnection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnConnectionRemoval(
        &self,
        oldconnection: windows_core::Ref<'_, IMbnConnection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnConnectionProfile_Impl for MobileBroadbandContractMock_Impl {
    fn GetProfileXmlData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UpdateProfile(&self, strprofile: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnConnectionProfileEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnProfileUpdate(
        &self,
        newprofile: windows_core::Ref<'_, IMbnConnectionProfile>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnConnectionProfileManager_Impl for MobileBroadbandContractMock_Impl {
    fn GetConnectionProfiles(
        &self,
        mbninterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetConnectionProfile(
        &self,
        mbninterface: windows_core::Ref<'_, IMbnInterface>,
        profilename: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMbnConnectionProfile> {
        self.not_implemented()
    }
    fn CreateConnectionProfile(
        &self,
        xmlprofile: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnConnectionProfileManagerEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnConnectionProfileArrival(
        &self,
        newconnectionprofile: windows_core::Ref<'_, IMbnConnectionProfile>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnConnectionProfileRemoval(
        &self,
        oldconnectionprofile: windows_core::Ref<'_, IMbnConnectionProfile>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnDeviceService_Impl for MobileBroadbandContractMock_Impl {
    fn QuerySupportedCommands(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn OpenCommandSession(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CloseCommandSession(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCommand(
        &self,
        commandid: u32,
        deviceservicedata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn QueryCommand(
        &self,
        commandid: u32,
        deviceservicedata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn OpenDataSession(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CloseDataSession(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn WriteData(
        &self,
        deviceservicedata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn InterfaceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DeviceServiceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsCommandSessionOpen(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsDataSessionOpen(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMbnDeviceServiceStateEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnSessionsStateChange(
        &self,
        interfaceid: &windows_core::BSTR,
        statechange: MBN_DEVICE_SERVICE_SESSIONS_STATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnDeviceServicesContext_Impl for MobileBroadbandContractMock_Impl {
    fn EnumerateDeviceServices(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetDeviceService(
        &self,
        deviceserviceid: &windows_core::BSTR,
    ) -> windows_core::Result<IMbnDeviceService> {
        self.not_implemented()
    }
    fn MaxCommandSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn MaxDataSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnDeviceServicesEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnQuerySupportedCommandsComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        commandidlist: *const windows::Win32::System::Com::SAFEARRAY,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOpenCommandSessionComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCloseCommandSessionComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetCommandComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        responseid: u32,
        deviceservicedata: *const windows::Win32::System::Com::SAFEARRAY,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQueryCommandComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        responseid: u32,
        deviceservicedata: *const windows::Win32::System::Com::SAFEARRAY,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEventNotification(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        eventid: u32,
        deviceservicedata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOpenDataSessionComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCloseDataSessionComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnWriteDataComplete(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        status: windows_core::HRESULT,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnReadData(
        &self,
        deviceservice: windows_core::Ref<'_, IMbnDeviceService>,
        deviceservicedata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInterfaceStateChange(
        &self,
        interfaceid: &windows_core::BSTR,
        statechange: MBN_DEVICE_SERVICES_INTERFACE_STATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnDeviceServicesManager_Impl for MobileBroadbandContractMock_Impl {
    fn GetDeviceServicesContext(
        &self,
        networkinterfaceid: &windows_core::BSTR,
    ) -> windows_core::Result<IMbnDeviceServicesContext> {
        self.not_implemented()
    }
}

impl IMbnInterface_Impl for MobileBroadbandContractMock_Impl {
    fn InterfaceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetInterfaceCapability(
        &self,
        interfacecaps: *mut MBN_INTERFACE_CAPS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubscriberInformation(&self) -> windows_core::Result<IMbnSubscriberInformation> {
        self.not_implemented()
    }
    fn GetReadyState(&self) -> windows_core::Result<MBN_READY_STATE> {
        self.not_implemented()
    }
    fn InEmergencyMode(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetHomeProvider(&self) -> windows_core::Result<MBN_PROVIDER> {
        self.not_implemented()
    }
    fn GetPreferredProviders(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetPreferredProviders(
        &self,
        preferredproviders: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetVisibleProviders(
        &self,
        age: *mut u32,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn ScanNetwork(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetConnection(&self) -> windows_core::Result<IMbnConnection> {
        self.not_implemented()
    }
}

impl IMbnInterfaceEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnInterfaceCapabilityAvailable(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSubscriberInformationChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnReadyStateChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEmergencyModeChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnHomeProviderAvailable(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPreferredProvidersChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetPreferredProvidersComplete(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnScanNetworkComplete(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnInterfaceManager_Impl for MobileBroadbandContractMock_Impl {
    fn GetInterface(
        &self,
        interfaceid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMbnInterface> {
        self.not_implemented()
    }
    fn GetInterfaces(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IMbnInterfaceManagerEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnInterfaceArrival(
        &self,
        newinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInterfaceRemoval(
        &self,
        oldinterface: windows_core::Ref<'_, IMbnInterface>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnMultiCarrier_Impl for MobileBroadbandContractMock_Impl {
    fn SetHomeProvider(&self, homeprovider: *const MBN_PROVIDER2) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPreferredProviders(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetVisibleProviders(
        &self,
        age: *mut u32,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetSupportedCellularClasses(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetCurrentCellularClass(&self) -> windows_core::Result<MBN_CELLULAR_CLASS> {
        self.not_implemented()
    }
    fn ScanNetwork(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnMultiCarrierEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnSetHomeProviderComplete(
        &self,
        mbninterface: windows_core::Ref<'_, IMbnMultiCarrier>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCurrentCellularClassChange(
        &self,
        mbninterface: windows_core::Ref<'_, IMbnMultiCarrier>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPreferredProvidersChange(
        &self,
        mbninterface: windows_core::Ref<'_, IMbnMultiCarrier>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnScanNetworkComplete(
        &self,
        mbninterface: windows_core::Ref<'_, IMbnMultiCarrier>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInterfaceCapabilityChange(
        &self,
        mbninterface: windows_core::Ref<'_, IMbnMultiCarrier>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnPin_Impl for MobileBroadbandContractMock_Impl {
    fn PinType(&self) -> windows_core::Result<MBN_PIN_TYPE> {
        self.not_implemented()
    }
    fn PinFormat(&self) -> windows_core::Result<MBN_PIN_FORMAT> {
        self.not_implemented()
    }
    fn PinLengthMin(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn PinLengthMax(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn PinMode(&self) -> windows_core::Result<MBN_PIN_MODE> {
        self.not_implemented()
    }
    fn Enable(&self, pin: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Disable(&self, pin: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Enter(&self, pin: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Change(
        &self,
        pin: &windows_core::PCWSTR,
        newpin: &windows_core::PCWSTR,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unblock(
        &self,
        puk: &windows_core::PCWSTR,
        newpin: &windows_core::PCWSTR,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPinManager(&self) -> windows_core::Result<IMbnPinManager> {
        self.not_implemented()
    }
}

impl IMbnPinEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnEnableComplete(
        &self,
        pin: windows_core::Ref<'_, IMbnPin>,
        pininfo: *const MBN_PIN_INFO,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDisableComplete(
        &self,
        pin: windows_core::Ref<'_, IMbnPin>,
        pininfo: *const MBN_PIN_INFO,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEnterComplete(
        &self,
        pin: windows_core::Ref<'_, IMbnPin>,
        pininfo: *const MBN_PIN_INFO,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChangeComplete(
        &self,
        pin: windows_core::Ref<'_, IMbnPin>,
        pininfo: *const MBN_PIN_INFO,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUnblockComplete(
        &self,
        pin: windows_core::Ref<'_, IMbnPin>,
        pininfo: *const MBN_PIN_INFO,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnPinManager_Impl for MobileBroadbandContractMock_Impl {
    fn GetPinList(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetPin(&self, pintype: MBN_PIN_TYPE) -> windows_core::Result<IMbnPin> {
        self.not_implemented()
    }
    fn GetPinState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnPinManagerEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnPinListAvailable(
        &self,
        pinmanager: windows_core::Ref<'_, IMbnPinManager>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnGetPinStateComplete(
        &self,
        pinmanager: windows_core::Ref<'_, IMbnPinManager>,
        pininfo: &MBN_PIN_INFO,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnRadio_Impl for MobileBroadbandContractMock_Impl {
    fn SoftwareRadioState(&self) -> windows_core::Result<MBN_RADIO> {
        self.not_implemented()
    }
    fn HardwareRadioState(&self) -> windows_core::Result<MBN_RADIO> {
        self.not_implemented()
    }
    fn SetSoftwareRadioState(&self, radiostate: MBN_RADIO) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnRadioEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnRadioStateChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnRadio>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetSoftwareRadioStateComplete(
        &self,
        newinterface: windows_core::Ref<'_, IMbnRadio>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnRegistration_Impl for MobileBroadbandContractMock_Impl {
    fn GetRegisterState(&self) -> windows_core::Result<MBN_REGISTER_STATE> {
        self.not_implemented()
    }
    fn GetRegisterMode(&self) -> windows_core::Result<MBN_REGISTER_MODE> {
        self.not_implemented()
    }
    fn GetProviderID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRoamingText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAvailableDataClasses(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentDataClass(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRegistrationNetworkError(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPacketAttachNetworkError(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRegisterMode(
        &self,
        registermode: MBN_REGISTER_MODE,
        providerid: &windows_core::PCWSTR,
        dataclass: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnRegistrationEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnRegisterModeAvailable(
        &self,
        newinterface: windows_core::Ref<'_, IMbnRegistration>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnRegisterStateChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnRegistration>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPacketServiceStateChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnRegistration>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetRegisterModeComplete(
        &self,
        newinterface: windows_core::Ref<'_, IMbnRegistration>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnServiceActivation_Impl for MobileBroadbandContractMock_Impl {
    fn Activate(
        &self,
        vendorspecificdata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnServiceActivationEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnActivationComplete(
        &self,
        serviceactivation: windows_core::Ref<'_, IMbnServiceActivation>,
        vendorspecificdata: *const windows::Win32::System::Com::SAFEARRAY,
        requestid: u32,
        status: windows_core::HRESULT,
        networkerror: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnSignal_Impl for MobileBroadbandContractMock_Impl {
    fn GetSignalStrength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSignalError(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMbnSignalEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnSignalStateChange(
        &self,
        newinterface: windows_core::Ref<'_, IMbnSignal>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnSms_Impl for MobileBroadbandContractMock_Impl {
    fn GetSmsConfiguration(&self) -> windows_core::Result<IMbnSmsConfiguration> {
        self.not_implemented()
    }
    fn SetSmsConfiguration(
        &self,
        smsconfiguration: windows_core::Ref<'_, IMbnSmsConfiguration>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SmsSendPdu(&self, pdudata: &windows_core::PCWSTR, size: u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SmsSendCdma(
        &self,
        address: &windows_core::PCWSTR,
        encoding: MBN_SMS_CDMA_ENCODING,
        language: MBN_SMS_CDMA_LANG,
        sizeincharacters: u32,
        message: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SmsSendCdmaPdu(
        &self,
        message: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SmsRead(
        &self,
        smsfilter: *const MBN_SMS_FILTER,
        smsformat: MBN_SMS_FORMAT,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SmsDelete(&self, smsfilter: *const MBN_SMS_FILTER) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSmsStatus(&self) -> windows_core::Result<MBN_SMS_STATUS_INFO> {
        self.not_implemented()
    }
}

impl IMbnSmsConfiguration_Impl for MobileBroadbandContractMock_Impl {
    fn ServiceCenterAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceCenterAddress(
        &self,
        scaddress: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxMessageIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CdmaShortMsgSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SmsFormat(&self) -> windows_core::Result<MBN_SMS_FORMAT> {
        self.not_implemented()
    }
    fn SetSmsFormat(&self, smsformat: MBN_SMS_FORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnSmsEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnSmsConfigurationChange(
        &self,
        sms: windows_core::Ref<'_, IMbnSms>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetSmsConfigurationComplete(
        &self,
        sms: windows_core::Ref<'_, IMbnSms>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSmsSendComplete(
        &self,
        sms: windows_core::Ref<'_, IMbnSms>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSmsReadComplete(
        &self,
        sms: windows_core::Ref<'_, IMbnSms>,
        smsformat: MBN_SMS_FORMAT,
        readmsgs: *const windows::Win32::System::Com::SAFEARRAY,
        moremsgs: windows::Win32::Foundation::VARIANT_BOOL,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSmsNewClass0Message(
        &self,
        sms: windows_core::Ref<'_, IMbnSms>,
        smsformat: MBN_SMS_FORMAT,
        readmsgs: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSmsDeleteComplete(
        &self,
        sms: windows_core::Ref<'_, IMbnSms>,
        requestid: u32,
        status: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSmsStatusChange(&self, sms: windows_core::Ref<'_, IMbnSms>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnSmsReadMsgPdu_Impl for MobileBroadbandContractMock_Impl {
    fn Index(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<MBN_MSG_STATUS> {
        self.not_implemented()
    }
    fn PduData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Message(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IMbnSmsReadMsgTextCdma_Impl for MobileBroadbandContractMock_Impl {
    fn Index(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<MBN_MSG_STATUS> {
        self.not_implemented()
    }
    fn Address(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Timestamp(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EncodingID(&self) -> windows_core::Result<MBN_SMS_CDMA_ENCODING> {
        self.not_implemented()
    }
    fn LanguageID(&self) -> windows_core::Result<MBN_SMS_CDMA_LANG> {
        self.not_implemented()
    }
    fn SizeInCharacters(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Message(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IMbnSubscriberInformation_Impl for MobileBroadbandContractMock_Impl {
    fn SubscriberID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SimIccID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TelephoneNumbers(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IMbnVendorSpecificEvents_Impl for MobileBroadbandContractMock_Impl {
    fn OnEventNotification(
        &self,
        vendoroperation: windows_core::Ref<'_, IMbnVendorSpecificOperation>,
        vendorspecificdata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetVendorSpecificComplete(
        &self,
        vendoroperation: windows_core::Ref<'_, IMbnVendorSpecificOperation>,
        vendorspecificdata: *const windows::Win32::System::Com::SAFEARRAY,
        requestid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMbnVendorSpecificOperation_Impl for MobileBroadbandContractMock_Impl {
    fn SetVendorSpecific(
        &self,
        vendorspecificdata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

#[test]
fn mobile_broadband_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MobileBroadbandContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IMbnConnection>();
            let _ = (interface.vtable().ConnectionID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InterfaceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Connect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Disconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectionState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVoiceCallState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActivationNetworkError)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnConnectionContext>();
            let _ =
                (interface.vtable().GetProvisionedContexts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProvisionedContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnConnectionContextEvents>();
            let _ = (interface.vtable().OnProvisionedContextListChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetProvisionedContextComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnConnectionEvents>();
            let _ = (interface.vtable().OnConnectComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnDisconnectComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnConnectStateChange)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OnVoiceCallStateChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnConnectionManager>();
            let _ = (interface.vtable().GetConnection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConnections)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnConnectionManagerEvents>();
            let _ =
                (interface.vtable().OnConnectionArrival)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OnConnectionRemoval)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnConnectionProfile>();
            let _ = (interface.vtable().GetProfileXmlData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMbnConnectionProfileEvents>();
            let _ = (interface.vtable().OnProfileUpdate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnConnectionProfileManager>();
            let _ = (interface.vtable().GetConnectionProfiles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConnectionProfile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateConnectionProfile)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnConnectionProfileManagerEvents>();
            let _ = (interface.vtable().OnConnectionProfileArrival)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnConnectionProfileRemoval)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnDeviceService>();
            let _ =
                (interface.vtable().QuerySupportedCommands)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenCommandSession)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CloseCommandSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenDataSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseDataSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InterfaceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceServiceID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsCommandSessionOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDataSessionOpen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnDeviceServiceStateEvents>();
            let _ = (interface.vtable().OnSessionsStateChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnDeviceServicesContext>();
            let _ = (interface.vtable().EnumerateDeviceServices)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDeviceService)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MaxCommandSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxDataSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnDeviceServicesEvents>();
            let _ = (interface.vtable().OnQuerySupportedCommandsComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOpenCommandSessionComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCloseCommandSessionComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetCommandComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQueryCommandComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnEventNotification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOpenDataSessionComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCloseDataSessionComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnWriteDataComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnReadData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnInterfaceStateChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnDeviceServicesManager>();
            let _ = (interface.vtable().GetDeviceServicesContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnInterface>();
            let _ = (interface.vtable().InterfaceID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetInterfaceCapability)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubscriberInformation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReadyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InEmergencyMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHomeProvider)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetPreferredProviders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreferredProviders)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVisibleProviders)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ScanNetwork)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnInterfaceEvents>();
            let _ = (interface.vtable().OnInterfaceCapabilityAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSubscriberInformationChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnReadyStateChange)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OnEmergencyModeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnHomeProviderAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnPreferredProvidersChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetPreferredProvidersComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnScanNetworkComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnInterfaceManager>();
            let _ = (interface.vtable().GetInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInterfaces)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnInterfaceManagerEvents>();
            let _ = (interface.vtable().OnInterfaceArrival)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnInterfaceRemoval)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnMultiCarrier>();
            let _ = (interface.vtable().SetHomeProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetPreferredProviders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVisibleProviders)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSupportedCellularClasses)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCurrentCellularClass)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ScanNetwork)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnMultiCarrierEvents>();
            let _ = (interface.vtable().OnSetHomeProviderComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCurrentCellularClassChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnPreferredProvidersChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnScanNetworkComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnInterfaceCapabilityChange)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnPin>();
            let _ = (interface.vtable().PinType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PinFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PinLengthMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PinLengthMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PinMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Disable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Enter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Change)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Unblock)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPinManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnPinEvents>();
            let _ = (interface.vtable().OnEnableComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnDisableComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnEnterComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnChangeComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnUnblockComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnPinManager>();
            let _ = (interface.vtable().GetPinList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPinState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnPinManagerEvents>();
            let _ = (interface.vtable().OnPinListAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnGetPinStateComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnRadio>();
            let _ = (interface.vtable().SoftwareRadioState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HardwareRadioState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSoftwareRadioState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnRadioEvents>();
            let _ = (interface.vtable().OnRadioStateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSetSoftwareRadioStateComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnRegistration>();
            let _ = (interface.vtable().GetRegisterState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRegisterMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProviderID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRoamingText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableDataClasses)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetCurrentDataClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRegistrationNetworkError)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPacketAttachNetworkError)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRegisterMode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnRegistrationEvents>();
            let _ = (interface.vtable().OnRegisterModeAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnRegisterStateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnPacketServiceStateChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetRegisterModeComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnServiceActivation>();
            let _ = (interface.vtable().Activate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnServiceActivationEvents>();
            let _ = (interface.vtable().OnActivationComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnSignal>();
            let _ = (interface.vtable().GetSignalStrength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignalError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnSignalEvents>();
            let _ =
                (interface.vtable().OnSignalStateChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnSms>();
            let _ =
                (interface.vtable().GetSmsConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSmsConfiguration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SmsSendPdu)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SmsSendCdma)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SmsSendCdmaPdu)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SmsRead)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SmsDelete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSmsStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnSmsConfiguration>();
            let _ =
                (interface.vtable().ServiceCenterAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceCenterAddress)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MaxMessageIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CdmaShortMsgSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SmsFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSmsFormat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnSmsEvents>();
            let _ = (interface.vtable().OnSmsConfigurationChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetSmsConfigurationComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSmsSendComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSmsReadComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSmsNewClass0Message)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSmsDeleteComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSmsStatusChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnSmsReadMsgPdu>();
            let _ = (interface.vtable().Index)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PduData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnSmsReadMsgTextCdma>();
            let _ = (interface.vtable().Index)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Timestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncodingID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LanguageID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeInCharacters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnSubscriberInformation>();
            let _ = (interface.vtable().SubscriberID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SimIccID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TelephoneNumbers)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMbnVendorSpecificEvents>();
            let _ = (interface.vtable().OnEventNotification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetVendorSpecificComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMbnVendorSpecificOperation>();
            let _ = (interface.vtable().SetVendorSpecific)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        175,
        "every cataloged Windows.Win32.NetworkManagement.MobileBroadband COM method and required base vtable slot was dispatched"
    );
}
