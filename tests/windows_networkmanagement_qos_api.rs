#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows_sys::core::GUID;
use windows_sys::Win32::NetworkManagement::QoS::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[test]
fn qos_handle_tracking_and_invalid_flow_error_paths_execute() {
    unsafe {
        let version = QOS_VERSION {
            MajorVersion: 1,
            MinorVersion: 0,
        };
        let mut qos = ptr::null_mut();
        if QOSCreateHandle(&raw const version, &raw mut qos) == 0 {
            eprintln!("skip: QOSCreateHandle failed");
            return;
        }
        assert!(!qos.is_null());

        assert_eq!(QOSStartTrackingClient(qos, ptr::null(), 0), 0);
        assert_eq!(QOSStopTrackingClient(qos, ptr::null(), 0), 0);

        let mut size = 0;
        assert_eq!(QOSEnumerateFlows(qos, &raw mut size, ptr::null_mut()), 0);
        eprintln!("QOSEnumerateFlows preflight size {size}");

        let mut flow_id = 0;
        assert_eq!(
            QOSAddSocketToFlow(qos, 0, ptr::null(), 0, 0, &raw mut flow_id),
            0
        );
        assert_eq!(QOSRemoveSocketFromFlow(qos, 0, flow_id, 0), 0);

        let mut operation_size = 0;
        assert_eq!(
            QOSQueryFlow(
                qos,
                u32::MAX,
                0,
                &raw mut operation_size,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(
            QOSSetFlow(qos, u32::MAX, 0, 0, ptr::null(), 0, ptr::null_mut(),),
            0
        );
        assert_eq!(
            QOSNotifyFlow(
                qos,
                u32::MAX,
                0,
                &raw mut operation_size,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
            ),
            0
        );
        let cancel_result = QOSCancel(qos, ptr::null());
        eprintln!("QOSCancel result {cancel_result}");
        assert_eq!(QOSCloseHandle(qos), 1);
    }
}

#[test]
fn traffic_client_enumeration_and_invalid_handle_error_paths_execute() {
    unsafe {
        let handlers = TCI_CLIENT_FUNC_LIST {
            ClNotifyHandler: None,
            ClAddFlowCompleteHandler: None,
            ClModifyFlowCompleteHandler: None,
            ClDeleteFlowCompleteHandler: None,
        };
        let mut client = ptr::null_mut();
        let register_result = TcRegisterClient(
            CURRENT_TCI_VERSION,
            ptr::null_mut(),
            &raw const handlers,
            &raw mut client,
        );
        if register_result != 0 {
            eprintln!("skip: TcRegisterClient failed {register_result}");
            return;
        }
        assert!(!client.is_null());

        let mut size = 0;
        let interfaces_result = TcEnumerateInterfaces(client, &raw mut size, ptr::null_mut());
        assert_ne!(interfaces_result, 0);
        assert!(size > 0);

        let empty_a = c"".as_ptr().cast();
        let empty_w = wide("");
        let mut interface = ptr::null_mut();
        assert_ne!(
            TcOpenInterfaceA(empty_a, client, ptr::null_mut(), &raw mut interface),
            0
        );
        assert_ne!(
            TcOpenInterfaceW(
                empty_w.as_ptr(),
                client,
                ptr::null_mut(),
                &raw mut interface
            ),
            0
        );

        let invalid = ptr::null_mut();
        let zero_guid = GUID::default();
        let mut size = 0;
        assert_ne!(TcCloseInterface(invalid), 0);
        assert_ne!(
            TcQueryInterface(
                invalid,
                &raw const zero_guid,
                false,
                &raw mut size,
                ptr::null_mut()
            ),
            0
        );
        assert_ne!(
            TcSetInterface(invalid, &raw const zero_guid, 0, ptr::null()),
            0
        );
        assert_ne!(
            TcQueryFlowA(
                empty_a,
                &raw const zero_guid,
                &raw mut size,
                ptr::null_mut()
            ),
            0
        );
        assert_ne!(
            TcQueryFlowW(
                empty_w.as_ptr(),
                &raw const zero_guid,
                &raw mut size,
                ptr::null_mut()
            ),
            0
        );
        assert_ne!(TcSetFlowA(empty_a, &raw const zero_guid, 0, ptr::null()), 0);
        assert_ne!(
            TcSetFlowW(empty_w.as_ptr(), &raw const zero_guid, 0, ptr::null()),
            0
        );

        let flow = TC_GEN_FLOW::default();
        let filter = TC_GEN_FILTER::default();
        let mut object = ptr::null_mut();
        assert_ne!(
            TcAddFlow(
                invalid,
                ptr::null_mut(),
                0,
                &raw const flow,
                &raw mut object
            ),
            0
        );
        assert_ne!(TcAddFilter(invalid, &raw const filter, &raw mut object), 0);
        assert_ne!(TcModifyFlow(invalid, &raw const flow), 0);
        assert_ne!(TcDeleteFlow(invalid), 0);
        assert_ne!(TcDeleteFilter(invalid), 0);

        let mut name_a = [0u8; 1];
        let mut name_w = [0u16; 1];
        assert_ne!(TcGetFlowNameA(invalid, 1, name_a.as_mut_ptr().cast()), 0);
        assert_ne!(TcGetFlowNameW(invalid, 1, name_w.as_mut_ptr()), 0);

        let mut enum_handle = ptr::null_mut();
        let mut flow_count = 0;
        let mut buffer_size = size_of::<ENUMERATION_BUFFER>() as u32;
        let mut enumeration = ENUMERATION_BUFFER::default();
        assert_ne!(
            TcEnumerateFlows(
                invalid,
                &raw mut enum_handle,
                &raw mut flow_count,
                &raw mut buffer_size,
                &raw mut enumeration,
            ),
            0
        );

        assert_eq!(TcDeregisterClient(client), 0);
    }
}
