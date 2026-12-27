#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::NetworkManagement::WindowsFirewall::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IDynamicPortMapping,
    IDispatch,
    IDynamicPortMappingCollection,
    IEnumNetConnection,
    IEnumNetSharingEveryConnection,
    IEnumNetSharingPortMapping,
    IEnumNetSharingPrivateConnection,
    IEnumNetSharingPublicConnection,
    INATEventManager,
    INATExternalIPAddressCallback,
    INATNumberOfEntriesCallback,
    INetConnection,
    INetConnectionConnectUi,
    INetConnectionManager,
    INetConnectionProps,
    INetFwAuthorizedApplication,
    INetFwAuthorizedApplications,
    INetFwIcmpSettings,
    INetFwMgr,
    INetFwOpenPort,
    INetFwOpenPorts,
    INetFwPolicy,
    INetFwPolicy2,
    INetFwProduct,
    INetFwProducts,
    INetFwProfile,
    INetFwRemoteAdminSettings,
    INetFwRule,
    INetFwRule2,
    INetFwRule3,
    INetFwRules,
    INetFwService,
    INetFwServiceRestriction,
    INetFwServices,
    INetSharingConfiguration,
    INetSharingEveryConnectionCollection,
    INetSharingManager,
    INetSharingPortMapping,
    INetSharingPortMappingCollection,
    INetSharingPortMappingProps,
    INetSharingPrivateConnectionCollection,
    INetSharingPublicConnectionCollection,
    IStaticPortMapping,
    IStaticPortMappingCollection,
    IUPnPNAT
)]
#[derive(Default)]
struct WindowsFirewallContractMock {
    invocations: AtomicUsize,
}

impl WindowsFirewallContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(WindowsFirewallContractMock_Impl);

impl IDynamicPortMapping_Impl for WindowsFirewallContractMock_Impl {
    fn ExternalIPAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RemoteHost(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ExternalPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Protocol(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InternalPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InternalClient(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LeaseDuration(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RenewLease(&self, lleasedurationdesired: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EditInternalClient(
        &self,
        bstrinternalclient: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self, vb: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditInternalPort(&self, linternalport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDynamicPortMappingCollection_Impl for WindowsFirewallContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        bstrremotehost: &windows_core::BSTR,
        lexternalport: i32,
        bstrprotocol: &windows_core::BSTR,
    ) -> windows_core::Result<IDynamicPortMapping> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        bstrremotehost: &windows_core::BSTR,
        lexternalport: i32,
        bstrprotocol: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(
        &self,
        bstrremotehost: &windows_core::BSTR,
        lexternalport: i32,
        bstrprotocol: &windows_core::BSTR,
        linternalport: i32,
        bstrinternalclient: &windows_core::BSTR,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
        bstrdescription: &windows_core::BSTR,
        lleaseduration: i32,
    ) -> windows_core::Result<IDynamicPortMapping> {
        self.not_implemented()
    }
}

impl IEnumNetConnection_Impl for WindowsFirewallContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut Option<INetConnection>,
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
    fn Clone(&self) -> windows_core::Result<IEnumNetConnection> {
        self.not_implemented()
    }
}

impl IEnumNetSharingEveryConnection_Impl for WindowsFirewallContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgvar: *mut windows::Win32::System::Variant::VARIANT,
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
    fn Clone(&self) -> windows_core::Result<IEnumNetSharingEveryConnection> {
        self.not_implemented()
    }
}

impl IEnumNetSharingPortMapping_Impl for WindowsFirewallContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgvar: *mut windows::Win32::System::Variant::VARIANT,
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
    fn Clone(&self) -> windows_core::Result<IEnumNetSharingPortMapping> {
        self.not_implemented()
    }
}

impl IEnumNetSharingPrivateConnection_Impl for WindowsFirewallContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgvar: *mut windows::Win32::System::Variant::VARIANT,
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
    fn Clone(&self) -> windows_core::Result<IEnumNetSharingPrivateConnection> {
        self.not_implemented()
    }
}

impl IEnumNetSharingPublicConnection_Impl for WindowsFirewallContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgvar: *mut windows::Win32::System::Variant::VARIANT,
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
    fn Clone(&self) -> windows_core::Result<IEnumNetSharingPublicConnection> {
        self.not_implemented()
    }
}

impl INATEventManager_Impl for WindowsFirewallContractMock_Impl {
    fn SetExternalIPAddressCallback(
        &self,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNumberOfEntriesCallback(
        &self,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INATExternalIPAddressCallback_Impl for WindowsFirewallContractMock_Impl {
    fn NewExternalIPAddress(
        &self,
        bstrnewexternalipaddress: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INATNumberOfEntriesCallback_Impl for WindowsFirewallContractMock_Impl {
    fn NewNumberOfEntries(&self, lnewnumberofentries: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetConnection_Impl for WindowsFirewallContractMock_Impl {
    fn Connect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Duplicate(
        &self,
        pszwduplicatename: &windows_core::PCWSTR,
    ) -> windows_core::Result<INetConnection> {
        self.not_implemented()
    }
    fn GetProperties(&self) -> windows_core::Result<*mut NETCON_PROPERTIES> {
        self.not_implemented()
    }
    fn GetUiObjectClassId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Rename(&self, pszwnewname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetConnectionConnectUi_Impl for WindowsFirewallContractMock_Impl {
    fn SetConnection(
        &self,
        pcon: windows_core::Ref<'_, INetConnection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Connect(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetConnectionManager_Impl for WindowsFirewallContractMock_Impl {
    fn EnumConnections(
        &self,
        flags: NETCONMGR_ENUM_FLAGS,
    ) -> windows_core::Result<IEnumNetConnection> {
        self.not_implemented()
    }
}

impl INetConnectionProps_Impl for WindowsFirewallContractMock_Impl {
    fn Guid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DeviceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<NETCON_STATUS> {
        self.not_implemented()
    }
    fn MediaType(&self) -> windows_core::Result<NETCON_MEDIATYPE> {
        self.not_implemented()
    }
    fn Characteristics(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl INetFwAuthorizedApplication_Impl for WindowsFirewallContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessImageFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProcessImageFileName(
        &self,
        imagefilename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IpVersion(&self) -> windows_core::Result<NET_FW_IP_VERSION> {
        self.not_implemented()
    }
    fn SetIpVersion(&self, ipversion: NET_FW_IP_VERSION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Scope(&self) -> windows_core::Result<NET_FW_SCOPE> {
        self.not_implemented()
    }
    fn SetScope(&self, scope: NET_FW_SCOPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteAddresses(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemoteAddresses(&self, remoteaddrs: &windows_core::BSTR) -> windows_core::Result<()> {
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
}

impl INetFwAuthorizedApplications_Impl for WindowsFirewallContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        app: windows_core::Ref<'_, INetFwAuthorizedApplication>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, imagefilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Item(
        &self,
        imagefilename: &windows_core::BSTR,
    ) -> windows_core::Result<INetFwAuthorizedApplication> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl INetFwIcmpSettings_Impl for WindowsFirewallContractMock_Impl {
    fn AllowOutboundDestinationUnreachable(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowOutboundDestinationUnreachable(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowRedirect(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowRedirect(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowInboundEchoRequest(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowInboundEchoRequest(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowOutboundTimeExceeded(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowOutboundTimeExceeded(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowOutboundParameterProblem(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowOutboundParameterProblem(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowOutboundSourceQuench(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowOutboundSourceQuench(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowInboundRouterRequest(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowInboundRouterRequest(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowInboundTimestampRequest(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowInboundTimestampRequest(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowInboundMaskRequest(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowInboundMaskRequest(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowOutboundPacketTooBig(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowOutboundPacketTooBig(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetFwMgr_Impl for WindowsFirewallContractMock_Impl {
    fn LocalPolicy(&self) -> windows_core::Result<INetFwPolicy> {
        self.not_implemented()
    }
    fn CurrentProfileType(&self) -> windows_core::Result<NET_FW_PROFILE_TYPE> {
        self.not_implemented()
    }
    fn RestoreDefaults(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPortAllowed(
        &self,
        imagefilename: &windows_core::BSTR,
        ipversion: NET_FW_IP_VERSION,
        portnumber: i32,
        localaddress: &windows_core::BSTR,
        ipprotocol: NET_FW_IP_PROTOCOL,
        allowed: *mut windows::Win32::System::Variant::VARIANT,
        restricted: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsIcmpTypeAllowed(
        &self,
        ipversion: NET_FW_IP_VERSION,
        localaddress: &windows_core::BSTR,
        r#type: u8,
        allowed: *mut windows::Win32::System::Variant::VARIANT,
        restricted: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetFwOpenPort_Impl for WindowsFirewallContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IpVersion(&self) -> windows_core::Result<NET_FW_IP_VERSION> {
        self.not_implemented()
    }
    fn SetIpVersion(&self, ipversion: NET_FW_IP_VERSION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Protocol(&self) -> windows_core::Result<NET_FW_IP_PROTOCOL> {
        self.not_implemented()
    }
    fn SetProtocol(&self, ipprotocol: NET_FW_IP_PROTOCOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Port(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPort(&self, portnumber: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Scope(&self) -> windows_core::Result<NET_FW_SCOPE> {
        self.not_implemented()
    }
    fn SetScope(&self, scope: NET_FW_SCOPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteAddresses(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemoteAddresses(&self, remoteaddrs: &windows_core::BSTR) -> windows_core::Result<()> {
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
    fn BuiltIn(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl INetFwOpenPorts_Impl for WindowsFirewallContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(&self, port: windows_core::Ref<'_, INetFwOpenPort>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, portnumber: i32, ipprotocol: NET_FW_IP_PROTOCOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Item(
        &self,
        portnumber: i32,
        ipprotocol: NET_FW_IP_PROTOCOL,
    ) -> windows_core::Result<INetFwOpenPort> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl INetFwPolicy_Impl for WindowsFirewallContractMock_Impl {
    fn CurrentProfile(&self) -> windows_core::Result<INetFwProfile> {
        self.not_implemented()
    }
    fn GetProfileByType(
        &self,
        profiletype: NET_FW_PROFILE_TYPE,
    ) -> windows_core::Result<INetFwProfile> {
        self.not_implemented()
    }
}

impl INetFwPolicy2_Impl for WindowsFirewallContractMock_Impl {
    fn CurrentProfileTypes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_FirewallEnabled(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn put_FirewallEnabled(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ExcludedInterfaces(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn put_ExcludedInterfaces(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
        interfaces: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_BlockAllInboundTraffic(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn put_BlockAllInboundTraffic(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
        block: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_NotificationsDisabled(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn put_NotificationsDisabled(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
        disabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_UnicastResponsesToMulticastBroadcastDisabled(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn put_UnicastResponsesToMulticastBroadcastDisabled(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
        disabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rules(&self) -> windows_core::Result<INetFwRules> {
        self.not_implemented()
    }
    fn ServiceRestriction(&self) -> windows_core::Result<INetFwServiceRestriction> {
        self.not_implemented()
    }
    fn EnableRuleGroup(
        &self,
        profiletypesbitmask: i32,
        group: &windows_core::BSTR,
        enable: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRuleGroupEnabled(
        &self,
        profiletypesbitmask: i32,
        group: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RestoreLocalFirewallDefaults(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DefaultInboundAction(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
    ) -> windows_core::Result<NET_FW_ACTION> {
        self.not_implemented()
    }
    fn put_DefaultInboundAction(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
        action: NET_FW_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DefaultOutboundAction(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
    ) -> windows_core::Result<NET_FW_ACTION> {
        self.not_implemented()
    }
    fn put_DefaultOutboundAction(
        &self,
        profiletype: NET_FW_PROFILE_TYPE2,
        action: NET_FW_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IsRuleGroupCurrentlyEnabled(
        &self,
        group: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn LocalPolicyModifyState(&self) -> windows_core::Result<NET_FW_MODIFY_STATE> {
        self.not_implemented()
    }
}

impl INetFwProduct_Impl for WindowsFirewallContractMock_Impl {
    fn RuleCategories(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetRuleCategories(
        &self,
        rulecategories: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, displayname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathToSignedProductExe(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl INetFwProducts_Impl for WindowsFirewallContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Register(
        &self,
        product: windows_core::Ref<'_, INetFwProduct>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<INetFwProduct> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl INetFwProfile_Impl for WindowsFirewallContractMock_Impl {
    fn Type(&self) -> windows_core::Result<NET_FW_PROFILE_TYPE> {
        self.not_implemented()
    }
    fn FirewallEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetFirewallEnabled(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionsNotAllowed(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetExceptionsNotAllowed(
        &self,
        notallowed: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotificationsDisabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetNotificationsDisabled(
        &self,
        disabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnicastResponsesToMulticastBroadcastDisabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUnicastResponsesToMulticastBroadcastDisabled(
        &self,
        disabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteAdminSettings(&self) -> windows_core::Result<INetFwRemoteAdminSettings> {
        self.not_implemented()
    }
    fn IcmpSettings(&self) -> windows_core::Result<INetFwIcmpSettings> {
        self.not_implemented()
    }
    fn GloballyOpenPorts(&self) -> windows_core::Result<INetFwOpenPorts> {
        self.not_implemented()
    }
    fn Services(&self) -> windows_core::Result<INetFwServices> {
        self.not_implemented()
    }
    fn AuthorizedApplications(&self) -> windows_core::Result<INetFwAuthorizedApplications> {
        self.not_implemented()
    }
}

impl INetFwRemoteAdminSettings_Impl for WindowsFirewallContractMock_Impl {
    fn IpVersion(&self) -> windows_core::Result<NET_FW_IP_VERSION> {
        self.not_implemented()
    }
    fn SetIpVersion(&self, ipversion: NET_FW_IP_VERSION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Scope(&self) -> windows_core::Result<NET_FW_SCOPE> {
        self.not_implemented()
    }
    fn SetScope(&self, scope: NET_FW_SCOPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteAddresses(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemoteAddresses(&self, remoteaddrs: &windows_core::BSTR) -> windows_core::Result<()> {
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
}

impl INetFwRule_Impl for WindowsFirewallContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, desc: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetApplicationName(&self, imagefilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceName(&self, servicename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Protocol(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProtocol(&self, protocol: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalPorts(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalPorts(&self, portnumbers: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotePorts(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemotePorts(&self, portnumbers: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalAddresses(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalAddresses(&self, localaddrs: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteAddresses(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemoteAddresses(&self, remoteaddrs: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IcmpTypesAndCodes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetIcmpTypesAndCodes(
        &self,
        icmptypesandcodes: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Direction(&self) -> windows_core::Result<NET_FW_RULE_DIRECTION> {
        self.not_implemented()
    }
    fn SetDirection(&self, dir: NET_FW_RULE_DIRECTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Interfaces(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetInterfaces(
        &self,
        interfaces: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InterfaceTypes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetInterfaceTypes(&self, interfacetypes: &windows_core::BSTR) -> windows_core::Result<()> {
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
    fn Grouping(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetGrouping(&self, context: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Profiles(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProfiles(&self, profiletypesbitmask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EdgeTraversal(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEdgeTraversal(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Action(&self) -> windows_core::Result<NET_FW_ACTION> {
        self.not_implemented()
    }
    fn SetAction(&self, action: NET_FW_ACTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetFwRule2_Impl for WindowsFirewallContractMock_Impl {
    fn EdgeTraversalOptions(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEdgeTraversalOptions(&self, loptions: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetFwRule3_Impl for WindowsFirewallContractMock_Impl {
    fn LocalAppPackageId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalAppPackageId(&self, wszpackageid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalUserOwner(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalUserOwner(&self, wszuserowner: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalUserAuthorizedList(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalUserAuthorizedList(
        &self,
        wszuserauthlist: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteUserAuthorizedList(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemoteUserAuthorizedList(
        &self,
        wszuserauthlist: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteMachineAuthorizedList(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemoteMachineAuthorizedList(
        &self,
        wszuserauthlist: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SecureFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSecureFlags(&self, loptions: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetFwRules_Impl for WindowsFirewallContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(&self, rule: windows_core::Ref<'_, INetFwRule>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Item(&self, name: &windows_core::BSTR) -> windows_core::Result<INetFwRule> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl INetFwService_Impl for WindowsFirewallContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<NET_FW_SERVICE_TYPE> {
        self.not_implemented()
    }
    fn Customized(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IpVersion(&self) -> windows_core::Result<NET_FW_IP_VERSION> {
        self.not_implemented()
    }
    fn SetIpVersion(&self, ipversion: NET_FW_IP_VERSION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Scope(&self) -> windows_core::Result<NET_FW_SCOPE> {
        self.not_implemented()
    }
    fn SetScope(&self, scope: NET_FW_SCOPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteAddresses(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRemoteAddresses(&self, remoteaddrs: &windows_core::BSTR) -> windows_core::Result<()> {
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
    fn GloballyOpenPorts(&self) -> windows_core::Result<INetFwOpenPorts> {
        self.not_implemented()
    }
}

impl INetFwServiceRestriction_Impl for WindowsFirewallContractMock_Impl {
    fn RestrictService(
        &self,
        servicename: &windows_core::BSTR,
        appname: &windows_core::BSTR,
        restrictservice: windows::Win32::Foundation::VARIANT_BOOL,
        servicesidrestricted: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceRestricted(
        &self,
        servicename: &windows_core::BSTR,
        appname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Rules(&self) -> windows_core::Result<INetFwRules> {
        self.not_implemented()
    }
}

impl INetFwServices_Impl for WindowsFirewallContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, svctype: NET_FW_SERVICE_TYPE) -> windows_core::Result<INetFwService> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl INetSharingConfiguration_Impl for WindowsFirewallContractMock_Impl {
    fn SharingEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SharingConnectionType(&self) -> windows_core::Result<SHARINGCONNECTIONTYPE> {
        self.not_implemented()
    }
    fn DisableSharing(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableSharing(&self, r#type: SHARINGCONNECTIONTYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InternetFirewallEnabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DisableInternetFirewall(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableInternetFirewall(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_EnumPortMappings(
        &self,
        flags: SHARINGCONNECTION_ENUM_FLAGS,
    ) -> windows_core::Result<INetSharingPortMappingCollection> {
        self.not_implemented()
    }
    fn AddPortMapping(
        &self,
        bstrname: &windows_core::BSTR,
        ucipprotocol: u8,
        usexternalport: u16,
        usinternalport: u16,
        dwoptions: u32,
        bstrtargetnameoripaddress: &windows_core::BSTR,
        etargettype: ICS_TARGETTYPE,
    ) -> windows_core::Result<INetSharingPortMapping> {
        self.not_implemented()
    }
    fn RemovePortMapping(
        &self,
        pmapping: windows_core::Ref<'_, INetSharingPortMapping>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetSharingEveryConnectionCollection_Impl for WindowsFirewallContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl INetSharingManager_Impl for WindowsFirewallContractMock_Impl {
    fn SharingInstalled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn get_EnumPublicConnections(
        &self,
        flags: SHARINGCONNECTION_ENUM_FLAGS,
    ) -> windows_core::Result<INetSharingPublicConnectionCollection> {
        self.not_implemented()
    }
    fn get_EnumPrivateConnections(
        &self,
        flags: SHARINGCONNECTION_ENUM_FLAGS,
    ) -> windows_core::Result<INetSharingPrivateConnectionCollection> {
        self.not_implemented()
    }
    fn get_INetSharingConfigurationForINetConnection(
        &self,
        pnetconnection: windows_core::Ref<'_, INetConnection>,
    ) -> windows_core::Result<INetSharingConfiguration> {
        self.not_implemented()
    }
    fn EnumEveryConnection(&self) -> windows_core::Result<INetSharingEveryConnectionCollection> {
        self.not_implemented()
    }
    fn get_NetConnectionProps(
        &self,
        pnetconnection: windows_core::Ref<'_, INetConnection>,
    ) -> windows_core::Result<INetConnectionProps> {
        self.not_implemented()
    }
}

impl INetSharingPortMapping_Impl for WindowsFirewallContractMock_Impl {
    fn Disable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<INetSharingPortMappingProps> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetSharingPortMappingCollection_Impl for WindowsFirewallContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl INetSharingPortMappingProps_Impl for WindowsFirewallContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IPProtocol(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn ExternalPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InternalPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Options(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TargetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TargetIPAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl INetSharingPrivateConnectionCollection_Impl for WindowsFirewallContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl INetSharingPublicConnectionCollection_Impl for WindowsFirewallContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IStaticPortMapping_Impl for WindowsFirewallContractMock_Impl {
    fn ExternalIPAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ExternalPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InternalPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Protocol(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InternalClient(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EditInternalClient(
        &self,
        bstrinternalclient: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self, vb: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditInternalPort(&self, linternalport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStaticPortMappingCollection_Impl for WindowsFirewallContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lexternalport: i32,
        bstrprotocol: &windows_core::BSTR,
    ) -> windows_core::Result<IStaticPortMapping> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        lexternalport: i32,
        bstrprotocol: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(
        &self,
        lexternalport: i32,
        bstrprotocol: &windows_core::BSTR,
        linternalport: i32,
        bstrinternalclient: &windows_core::BSTR,
        benabled: windows::Win32::Foundation::VARIANT_BOOL,
        bstrdescription: &windows_core::BSTR,
    ) -> windows_core::Result<IStaticPortMapping> {
        self.not_implemented()
    }
}

impl IUPnPNAT_Impl for WindowsFirewallContractMock_Impl {
    fn StaticPortMappingCollection(&self) -> windows_core::Result<IStaticPortMappingCollection> {
        self.not_implemented()
    }
    fn DynamicPortMappingCollection(&self) -> windows_core::Result<IDynamicPortMappingCollection> {
        self.not_implemented()
    }
    fn NATEventManager(&self) -> windows_core::Result<INATEventManager> {
        self.not_implemented()
    }
}

#[test]
fn windows_firewall_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(WindowsFirewallContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IDynamicPortMapping>();
            let _ = (interface.vtable().ExternalIPAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExternalPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InternalPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InternalClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LeaseDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenewLease)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EditInternalClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EditDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EditInternalPort)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IDynamicPortMappingCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Add)(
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
        }
        {
            let interface = object.as_interface::<IEnumNetConnection>();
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
            let interface = object.as_interface::<IEnumNetSharingEveryConnection>();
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
            let interface = object.as_interface::<IEnumNetSharingPortMapping>();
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
            let interface = object.as_interface::<IEnumNetSharingPrivateConnection>();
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
            let interface = object.as_interface::<IEnumNetSharingPublicConnection>();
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
            let interface = object.as_interface::<INATEventManager>();
            let _ = (interface.vtable().SetExternalIPAddressCallback)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNumberOfEntriesCallback)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INATExternalIPAddressCallback>();
            let _ =
                (interface.vtable().NewExternalIPAddress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INATNumberOfEntriesCallback>();
            let _ = (interface.vtable().NewNumberOfEntries)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetConnection>();
            let _ = (interface.vtable().Connect)(interface.as_raw());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Duplicate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUiObjectClassId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rename)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetConnectionConnectUi>();
            let _ = (interface.vtable().SetConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Connect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Disconnect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INetConnectionManager>();
            let _ = (interface.vtable().EnumConnections)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INetConnectionProps>();
            let _ = (interface.vtable().Guid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Characteristics)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwAuthorizedApplication>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ProcessImageFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessImageFileName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwAuthorizedApplications>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwIcmpSettings>();
            let _ = (interface.vtable().AllowOutboundDestinationUnreachable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowOutboundDestinationUnreachable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowRedirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowRedirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowInboundEchoRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowInboundEchoRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowOutboundTimeExceeded)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowOutboundTimeExceeded)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowOutboundParameterProblem)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowOutboundParameterProblem)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowOutboundSourceQuench)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowOutboundSourceQuench)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowInboundRouterRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowInboundRouterRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowInboundTimestampRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowInboundTimestampRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowInboundMaskRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowInboundMaskRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowOutboundPacketTooBig)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowOutboundPacketTooBig)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INetFwMgr>();
            let _ = (interface.vtable().LocalPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentProfileType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestoreDefaults)(interface.as_raw());
            let _ = (interface.vtable().IsPortAllowed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsIcmpTypeAllowed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INetFwOpenPort>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProtocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Port)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BuiltIn)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwOpenPorts>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwPolicy>();
            let _ = (interface.vtable().CurrentProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProfileByType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INetFwPolicy2>();
            let _ =
                (interface.vtable().CurrentProfileTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_FirewallEnabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_FirewallEnabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ExcludedInterfaces)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_ExcludedInterfaces)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_BlockAllInboundTraffic)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_BlockAllInboundTraffic)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_NotificationsDisabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_NotificationsDisabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .get_UnicastResponsesToMulticastBroadcastDisabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .put_UnicastResponsesToMulticastBroadcastDisabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Rules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceRestriction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableRuleGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsRuleGroupEnabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RestoreLocalFirewallDefaults)(interface.as_raw());
            let _ = (interface.vtable().get_DefaultInboundAction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_DefaultInboundAction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_DefaultOutboundAction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_DefaultOutboundAction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_IsRuleGroupCurrentlyEnabled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().LocalPolicyModifyState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwProduct>();
            let _ = (interface.vtable().RuleCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRuleCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().PathToSignedProductExe)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwProducts>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Register)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwProfile>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirewallEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFirewallEnabled)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ExceptionsNotAllowed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExceptionsNotAllowed)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().NotificationsDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotificationsDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .UnicastResponsesToMulticastBroadcastDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .SetUnicastResponsesToMulticastBroadcastDisabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RemoteAdminSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IcmpSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GloballyOpenPorts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Services)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AuthorizedApplications)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwRemoteAdminSettings>();
            let _ = (interface.vtable().IpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwRule>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProtocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalPorts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalPorts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemotePorts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemotePorts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IcmpTypesAndCodes)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetIcmpTypesAndCodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Interfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InterfaceTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterfaceTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Grouping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGrouping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProfiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EdgeTraversal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEdgeTraversal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Action)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwRule2>();
            let _ =
                (interface.vtable().EdgeTraversalOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEdgeTraversalOptions)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INetFwRule3>();
            let _ = (interface.vtable().LocalAppPackageId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLocalAppPackageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalUserOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalUserOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalUserAuthorizedList)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLocalUserAuthorizedList)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoteUserAuthorizedList)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRemoteUserAuthorizedList)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoteMachineAuthorizedList)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRemoteMachineAuthorizedList)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SecureFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecureFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwRules>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwService>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Customized)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIpVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GloballyOpenPorts)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwServiceRestriction>();
            let _ = (interface.vtable().RestrictService)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ServiceRestricted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Rules)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetFwServices>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetSharingConfiguration>();
            let _ = (interface.vtable().SharingEnabled)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SharingConnectionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisableSharing)(interface.as_raw());
            let _ = (interface.vtable().EnableSharing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InternetFirewallEnabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DisableInternetFirewall)(interface.as_raw());
            let _ = (interface.vtable().EnableInternetFirewall)(interface.as_raw());
            let _ = (interface.vtable().get_EnumPortMappings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPortMapping)(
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
            let _ = (interface.vtable().RemovePortMapping)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetSharingEveryConnectionCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetSharingManager>();
            let _ = (interface.vtable().SharingInstalled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_EnumPublicConnections)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_EnumPrivateConnections)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .get_INetSharingConfigurationForINetConnection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EnumEveryConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_NetConnectionProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INetSharingPortMapping>();
            let _ = (interface.vtable().Disable)(interface.as_raw());
            let _ = (interface.vtable().Enable)(interface.as_raw());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INetSharingPortMappingCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetSharingPortMappingProps>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IPProtocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExternalPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InternalPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Options)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetIPAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetSharingPrivateConnectionCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetSharingPublicConnectionCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStaticPortMapping>();
            let _ = (interface.vtable().ExternalIPAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExternalPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InternalPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InternalClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EditInternalClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EditDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EditInternalPort)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStaticPortMappingCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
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
        }
        {
            let interface = object.as_interface::<IUPnPNAT>();
            let _ = (interface.vtable().StaticPortMappingCollection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DynamicPortMappingCollection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().NATEventManager)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        309,
        "every cataloged Windows.Win32.NetworkManagement.WindowsFirewall COM method and required base vtable slot was dispatched"
    );
}
