#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::DesktopSharing::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IRDPSRAPIApplication,
    IDispatch,
    IRDPSRAPIApplicationFilter,
    IRDPSRAPIApplicationList,
    IRDPSRAPIAttendee,
    IRDPSRAPIAttendeeDisconnectInfo,
    IRDPSRAPIAttendeeManager,
    IRDPSRAPIAudioStream,
    IRDPSRAPIClipboardUseEvents,
    IRDPSRAPIDebug,
    IRDPSRAPIFrameBuffer,
    IRDPSRAPIInvitation,
    IRDPSRAPIInvitationManager,
    IRDPSRAPIPerfCounterLogger,
    IRDPSRAPIPerfCounterLoggingManager,
    IRDPSRAPISessionProperties,
    IRDPSRAPISharingSession,
    IRDPSRAPISharingSession2,
    IRDPSRAPITcpConnectionInfo,
    IRDPSRAPITransportStream,
    IRDPSRAPITransportStreamBuffer,
    IRDPSRAPITransportStreamEvents,
    IRDPSRAPIViewer,
    IRDPSRAPIVirtualChannel,
    IRDPSRAPIVirtualChannelManager,
    IRDPSRAPIWindow,
    IRDPSRAPIWindowList,
    IRDPViewerInputSink
)]
#[derive(Default)]
struct DesktopSharingContractMock {
    invocations: AtomicUsize,
}

impl DesktopSharingContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(DesktopSharingContractMock_Impl);

impl IRDPSRAPIApplication_Impl for DesktopSharingContractMock_Impl {
    fn Windows(&self) -> windows_core::Result<IRDPSRAPIWindowList> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Shared(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShared(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IRDPSRAPIApplicationFilter_Impl for DesktopSharingContractMock_Impl {
    fn Applications(&self) -> windows_core::Result<IRDPSRAPIApplicationList> {
        self.not_implemented()
    }
    fn Windows(&self) -> windows_core::Result<IRDPSRAPIWindowList> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPIApplicationList_Impl for DesktopSharingContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, item: i32) -> windows_core::Result<IRDPSRAPIApplication> {
        self.not_implemented()
    }
}

impl IRDPSRAPIAttendee_Impl for DesktopSharingContractMock_Impl {
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RemoteName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ControlLevel(&self) -> windows_core::Result<CTRL_LEVEL> {
        self.not_implemented()
    }
    fn SetControlLevel(&self, pnewval: CTRL_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invitation(&self) -> windows_core::Result<IRDPSRAPIInvitation> {
        self.not_implemented()
    }
    fn TerminateConnection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ConnectivityInfo(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IRDPSRAPIAttendeeDisconnectInfo_Impl for DesktopSharingContractMock_Impl {
    fn Attendee(&self) -> windows_core::Result<IRDPSRAPIAttendee> {
        self.not_implemented()
    }
    fn Reason(&self) -> windows_core::Result<ATTENDEE_DISCONNECT_REASON> {
        self.not_implemented()
    }
    fn Code(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IRDPSRAPIAttendeeManager_Impl for DesktopSharingContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, id: i32) -> windows_core::Result<IRDPSRAPIAttendee> {
        self.not_implemented()
    }
}

impl IRDPSRAPIAudioStream_Impl for DesktopSharingContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBuffer(
        &self,
        ppbdata: *mut *mut u8,
        pcbdata: *mut u32,
        ptimestamp: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeBuffer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPIClipboardUseEvents_Impl for DesktopSharingContractMock_Impl {
    fn OnPasteFromClipboard(
        &self,
        clipboardformat: u32,
        pattendee: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IRDPSRAPIDebug_Impl for DesktopSharingContractMock_Impl {
    fn SetCLXCmdLine(&self, clxcmdline: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CLXCmdLine(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRDPSRAPIFrameBuffer_Impl for DesktopSharingContractMock_Impl {
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Bpp(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetFrameBufferBits(
        &self,
        x: i32,
        y: i32,
        width: i32,
        heigth: i32,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IRDPSRAPIInvitation_Impl for DesktopSharingContractMock_Impl {
    fn ConnectionString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GroupName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Password(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AttendeeLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAttendeeLimit(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Revoked(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetRevoked(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPIInvitationManager_Impl for DesktopSharingContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        item: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IRDPSRAPIInvitation> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CreateInvitation(
        &self,
        bstrauthstring: &windows_core::BSTR,
        bstrgroupname: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
        attendeelimit: i32,
    ) -> windows_core::Result<IRDPSRAPIInvitation> {
        self.not_implemented()
    }
}

impl IRDPSRAPIPerfCounterLogger_Impl for DesktopSharingContractMock_Impl {
    fn LogValue(&self, lvalue: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPIPerfCounterLoggingManager_Impl for DesktopSharingContractMock_Impl {
    fn CreateLogger(
        &self,
        bstrcountername: &windows_core::BSTR,
    ) -> windows_core::Result<IRDPSRAPIPerfCounterLogger> {
        self.not_implemented()
    }
}

impl IRDPSRAPISessionProperties_Impl for DesktopSharingContractMock_Impl {
    fn get_Property(
        &self,
        propertyname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn put_Property(
        &self,
        propertyname: &windows_core::BSTR,
        newval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPISharingSession_Impl for DesktopSharingContractMock_Impl {
    fn Open(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetColorDepth(&self, colordepth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ColorDepth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<IRDPSRAPISessionProperties> {
        self.not_implemented()
    }
    fn Attendees(&self) -> windows_core::Result<IRDPSRAPIAttendeeManager> {
        self.not_implemented()
    }
    fn Invitations(&self) -> windows_core::Result<IRDPSRAPIInvitationManager> {
        self.not_implemented()
    }
    fn ApplicationFilter(&self) -> windows_core::Result<IRDPSRAPIApplicationFilter> {
        self.not_implemented()
    }
    fn VirtualChannelManager(&self) -> windows_core::Result<IRDPSRAPIVirtualChannelManager> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectToClient(
        &self,
        bstrconnectionstring: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDesktopSharedRect(
        &self,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDesktopSharedRect(
        &self,
        pleft: *mut i32,
        ptop: *mut i32,
        pright: *mut i32,
        pbottom: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPISharingSession2_Impl for DesktopSharingContractMock_Impl {
    fn ConnectUsingTransportStream(
        &self,
        pstream: windows_core::Ref<'_, IRDPSRAPITransportStream>,
        bstrgroup: &windows_core::BSTR,
        bstrauthenticatedattendeename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FrameBuffer(&self) -> windows_core::Result<IRDPSRAPIFrameBuffer> {
        self.not_implemented()
    }
    fn SendControlLevelChangeResponse(
        &self,
        pattendee: windows_core::Ref<'_, IRDPSRAPIAttendee>,
        requestedlevel: CTRL_LEVEL,
        reasoncode: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPITcpConnectionInfo_Impl for DesktopSharingContractMock_Impl {
    fn Protocol(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LocalPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LocalIP(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PeerPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PeerIP(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRDPSRAPITransportStream_Impl for DesktopSharingContractMock_Impl {
    fn AllocBuffer(&self, maxpayload: i32) -> windows_core::Result<IRDPSRAPITransportStreamBuffer> {
        self.not_implemented()
    }
    fn FreeBuffer(
        &self,
        pbuffer: windows_core::Ref<'_, IRDPSRAPITransportStreamBuffer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteBuffer(
        &self,
        pbuffer: windows_core::Ref<'_, IRDPSRAPITransportStreamBuffer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBuffer(
        &self,
        pbuffer: windows_core::Ref<'_, IRDPSRAPITransportStreamBuffer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(
        &self,
        pcallbacks: windows_core::Ref<'_, IRDPSRAPITransportStreamEvents>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPITransportStreamBuffer_Impl for DesktopSharingContractMock_Impl {
    fn Storage(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn StorageSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PayloadSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPayloadSize(&self, lval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PayloadOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPayloadOffset(&self, lretval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFlags(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Context(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetContext(
        &self,
        pcontext: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRDPSRAPITransportStreamEvents_Impl for DesktopSharingContractMock_Impl {
    fn OnWriteCompleted(&self, pbuffer: windows_core::Ref<'_, IRDPSRAPITransportStreamBuffer>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnReadCompleted(&self, pbuffer: windows_core::Ref<'_, IRDPSRAPITransportStreamBuffer>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnStreamClosed(&self, hrreason: windows_core::HRESULT) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IRDPSRAPIViewer_Impl for DesktopSharingContractMock_Impl {
    fn Connect(
        &self,
        bstrconnectionstring: &windows_core::BSTR,
        bstrname: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Attendees(&self) -> windows_core::Result<IRDPSRAPIAttendeeManager> {
        self.not_implemented()
    }
    fn Invitations(&self) -> windows_core::Result<IRDPSRAPIInvitationManager> {
        self.not_implemented()
    }
    fn ApplicationFilter(&self) -> windows_core::Result<IRDPSRAPIApplicationFilter> {
        self.not_implemented()
    }
    fn VirtualChannelManager(&self) -> windows_core::Result<IRDPSRAPIVirtualChannelManager> {
        self.not_implemented()
    }
    fn SetSmartSizing(
        &self,
        vbsmartsizing: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SmartSizing(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RequestControl(&self, ctrllevel: CTRL_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisconnectedText(
        &self,
        bstrdisconnectedtext: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectedText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RequestColorDepthChange(&self, bpp: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<IRDPSRAPISessionProperties> {
        self.not_implemented()
    }
    fn StartReverseConnectListener(
        &self,
        bstrconnectionstring: &windows_core::BSTR,
        bstrusername: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRDPSRAPIVirtualChannel_Impl for DesktopSharingContractMock_Impl {
    fn SendData(
        &self,
        bstrdata: &windows_core::BSTR,
        lattendeeid: i32,
        channelsendflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAccess(
        &self,
        lattendeeid: i32,
        accesstype: CHANNEL_ACCESS_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<CHANNEL_PRIORITY> {
        self.not_implemented()
    }
}

impl IRDPSRAPIVirtualChannelManager_Impl for DesktopSharingContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        item: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IRDPSRAPIVirtualChannel> {
        self.not_implemented()
    }
    fn CreateVirtualChannel(
        &self,
        bstrchannelname: &windows_core::BSTR,
        priority: CHANNEL_PRIORITY,
        channelflags: u32,
    ) -> windows_core::Result<IRDPSRAPIVirtualChannel> {
        self.not_implemented()
    }
}

impl IRDPSRAPIWindow_Impl for DesktopSharingContractMock_Impl {
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Application(&self) -> windows_core::Result<IRDPSRAPIApplication> {
        self.not_implemented()
    }
    fn Shared(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShared(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Show(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IRDPSRAPIWindowList_Impl for DesktopSharingContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, item: i32) -> windows_core::Result<IRDPSRAPIWindow> {
        self.not_implemented()
    }
}

impl IRDPViewerInputSink_Impl for DesktopSharingContractMock_Impl {
    fn SendMouseButtonEvent(
        &self,
        buttontype: RDPSRAPI_MOUSE_BUTTON_TYPE,
        vbbuttondown: windows::Win32::Foundation::VARIANT_BOOL,
        xpos: u32,
        ypos: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendMouseMoveEvent(&self, xpos: u32, ypos: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendMouseWheelEvent(&self, wheelrotation: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendKeyboardEvent(
        &self,
        codetype: RDPSRAPI_KBD_CODE_TYPE,
        keycode: u16,
        vbkeyup: windows::Win32::Foundation::VARIANT_BOOL,
        vbrepeat: windows::Win32::Foundation::VARIANT_BOOL,
        vbextended: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendSyncEvent(&self, syncflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginTouchFrame(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTouchInput(
        &self,
        contactid: u32,
        event: u32,
        x: i32,
        y: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndTouchFrame(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn desktop_sharing_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(DesktopSharingContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IRDPSRAPIApplication>();
            let _ = (interface.vtable().Windows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shared)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShared)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IRDPSRAPIApplicationFilter>();
            let _ = (interface.vtable().Applications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Windows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIApplicationList>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPIAttendee>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ControlLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetControlLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Invitation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminateConnection)(interface.as_raw());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectivityInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIAttendeeDisconnectInfo>();
            let _ = (interface.vtable().Attendee)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Code)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIAttendeeManager>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPIAudioStream>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().GetBuffer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIClipboardUseEvents>();
            let _ = (interface.vtable().OnPasteFromClipboard)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPIDebug>();
            let _ = (interface.vtable().SetCLXCmdLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CLXCmdLine)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIFrameBuffer>();
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bpp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameBufferBits)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPIInvitation>();
            let _ = (interface.vtable().ConnectionString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GroupName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Password)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttendeeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttendeeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revoked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRevoked)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIInvitationManager>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateInvitation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPIPerfCounterLogger>();
            let _ = (interface.vtable().LogValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIPerfCounterLoggingManager>();
            let _ = (interface.vtable().CreateLogger)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPISessionProperties>();
            let _ = (interface.vtable().get_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPISharingSession>();
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().SetColorDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ColorDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Attendees)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Invitations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationFilter)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().VirtualChannelManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().ConnectToClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesktopSharedRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDesktopSharedRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPISharingSession2>();
            let _ = (interface.vtable().ConnectUsingTransportStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FrameBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendControlLevelChangeResponse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPITcpConnectionInfo>();
            let _ = (interface.vtable().Protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalIP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PeerPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PeerIP)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPITransportStream>();
            let _ = (interface.vtable().AllocBuffer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRDPSRAPITransportStreamBuffer>();
            let _ = (interface.vtable().Storage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StorageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PayloadSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPayloadSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PayloadOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPayloadOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Context)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPITransportStreamEvents>();
            let _ = (interface.vtable().OnWriteCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnReadCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnStreamClosed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIViewer>();
            let _ = (interface.vtable().Connect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Attendees)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Invitations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationFilter)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().VirtualChannelManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSmartSizing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SmartSizing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestControl)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDisconnectedText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectedText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestColorDepthChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartReverseConnectListener)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPIVirtualChannel>();
            let _ = (interface.vtable().SendData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAccess)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIVirtualChannelManager>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateVirtualChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPSRAPIWindow>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shared)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShared)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRDPSRAPIWindowList>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRDPViewerInputSink>();
            let _ = (interface.vtable().SendMouseButtonEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendMouseMoveEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SendMouseWheelEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendKeyboardEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendSyncEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginTouchFrame)(interface.as_raw());
            let _ = (interface.vtable().AddTouchInput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndTouchFrame)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        136,
        "every cataloged Windows.Win32.System.DesktopSharing COM method and required base vtable slot was dispatched"
    );
}
