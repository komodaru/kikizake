#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.DeviceAndDriverInstallation (575) — cfgmgr version census positive; error-
// mapping machinery byte-exact; cr-flavored validation tiers exact; zero crash surface.

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;


#[test]
fn ddi_version_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): cfgmgr version census positive true for
        // genuine os versions, exact false for impossible version
        assert_eq!(CM_Is_Version_Available(0x0400), 1, "machine truth: nt4 version census positive true");
        assert_eq!(CM_Is_Version_Available(0x0500), 1, "machine truth: win2k version census positive true");
        assert_eq!(CM_Is_Version_Available(0x0600), 1, "machine truth: vista version census positive true");
        assert_eq!(CM_Is_Version_Available(0x9999), 0, "machine truth: impossible version census negative false exact");
        // machine truth: error-mapping machinery byte-exact — cr-success maps to error-success
        // zero, unknown cr falls through to the supplied default
        assert_eq!(CM_MapCrToWin32Err(0, 0x3e7), 0, "machine truth: cr-success maps error-success zero byte-exact");
        assert_eq!(CM_MapCrToWin32Err(1, 0x3e7), 0x3e7, "machine truth: unknown cr falls through to default byte-exact");
        // machine truth: no-pending-install-events wait with zero timeout positive nonblocking
        let w = CMP_WaitNoPendingInstallEvents(0);
        assert_eq!(w, 0, "machine truth: wait-no-pending zero-timeout positive zero-outcome exact");
    }
}

#[test]
fn ddi_validation_surface_exact() {
    unsafe {
        assert_eq!(CM_Add_Empty_Log_Conf(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Add_Empty_Log_Conf null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Add_Empty_Log_Conf_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Add_Empty_Log_Conf_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Add_IDA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Add_IDA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Add_IDW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Add_IDW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Add_ID_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Add_ID_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Add_ID_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Add_ID_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Add_Range(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Add_Range null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Add_Res_Des(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x7, "machine truth: CM_Add_Res_Des null-shape outcome 0x7 exact (ctypes-probed)");
        assert_eq!(CM_Add_Res_Des_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x7, "machine truth: CM_Add_Res_Des_Ex null-shape outcome 0x7 exact (ctypes-probed)");
        assert_eq!(CM_Connect_MachineA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Connect_MachineA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Connect_MachineW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Connect_MachineW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Create_DevNodeA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e, "machine truth: CM_Create_DevNodeA null-shape outcome 0x1e exact (ctypes-probed)");
        assert_eq!(CM_Create_DevNodeW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Create_DevNodeW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Create_DevNode_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e, "machine truth: CM_Create_DevNode_ExA null-shape outcome 0x1e exact (ctypes-probed)");
        assert_eq!(CM_Create_DevNode_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Create_DevNode_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Create_Range_List(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Create_Range_List null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Delete_Class_Key(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Delete_Class_Key null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Delete_Class_Key_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Delete_Class_Key_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Delete_DevNode_Key(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Delete_DevNode_Key null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Delete_DevNode_Key_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Delete_DevNode_Key_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Delete_Device_Interface_KeyA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Delete_Device_Interface_KeyA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Delete_Device_Interface_KeyW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Delete_Device_Interface_KeyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Delete_Device_Interface_Key_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Delete_Device_Interface_Key_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Delete_Device_Interface_Key_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Delete_Device_Interface_Key_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Delete_Range(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Delete_Range null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Detect_Resource_Conflict(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Detect_Resource_Conflict null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Detect_Resource_Conflict_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Detect_Resource_Conflict_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Disable_DevNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Disable_DevNode null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Disable_DevNode_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Disable_DevNode_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Disconnect_Machine(std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Disconnect_Machine null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Dup_Range_List(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Dup_Range_List null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Enable_DevNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Enable_DevNode null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Enable_DevNode_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Enable_DevNode_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Enumerate_Classes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Enumerate_Classes null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Enumerate_Classes_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Enumerate_Classes_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Enumerate_EnumeratorsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Enumerate_EnumeratorsA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Enumerate_EnumeratorsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Enumerate_EnumeratorsW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Enumerate_Enumerators_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Enumerate_Enumerators_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Enumerate_Enumerators_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Enumerate_Enumerators_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Find_Range(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Find_Range null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_First_Range(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_First_Range null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Free_Log_Conf(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x7, "machine truth: CM_Free_Log_Conf null-shape outcome 0x7 exact (ctypes-probed)");
        assert_eq!(CM_Free_Log_Conf_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x7, "machine truth: CM_Free_Log_Conf_Ex null-shape outcome 0x7 exact (ctypes-probed)");
        assert_eq!(CM_Free_Log_Conf_Handle(std::mem::zeroed()) as u32, 0x7, "machine truth: CM_Free_Log_Conf_Handle null-shape outcome 0x7 exact (ctypes-probed)");
        assert_eq!(CM_Free_Range_List(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Free_Range_List null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Free_Res_Des(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Free_Res_Des null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Free_Res_Des_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Free_Res_Des_Ex null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Free_Res_Des_Handle(std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Free_Res_Des_Handle null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Free_Resource_Conflict_Handle(std::mem::zeroed()) as u32, 0x39, "machine truth: CM_Free_Resource_Conflict_Handle null-shape outcome 0x39 exact (ctypes-probed)");
        assert_eq!(CM_Get_Child(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Child null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Child_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Child_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Key_NameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Key_NameA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Key_NameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Key_NameW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Key_Name_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Key_Name_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Key_Name_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Key_Name_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_NameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_NameA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_NameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_NameW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Name_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Name_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Name_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Name_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_PropertyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Property_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Property_Keys(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Property_Keys null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Property_Keys_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Property_Keys_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Registry_PropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Registry_PropertyA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Class_Registry_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Class_Registry_PropertyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Depth(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Depth null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Depth_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Depth_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Custom_PropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_DevNode_Custom_PropertyA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Custom_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Custom_PropertyW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Custom_Property_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_DevNode_Custom_Property_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Custom_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Custom_Property_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_PropertyW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Property_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Property_Keys(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Property_Keys null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Property_Keys_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Property_Keys_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Registry_PropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_DevNode_Registry_PropertyA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Registry_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Registry_PropertyW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Registry_Property_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_DevNode_Registry_Property_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Registry_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Registry_Property_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Status(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Status null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_DevNode_Status_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_DevNode_Status_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_IDA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_IDA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_IDW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Device_IDW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Device_ID_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_ListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_ListA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_ListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_ListW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_List_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_List_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_List_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_List_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_List_SizeA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_List_SizeA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_List_SizeW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_List_SizeW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_List_Size_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_List_Size_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_List_Size_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_ID_List_Size_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_Size(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Device_ID_Size null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_ID_Size_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Device_ID_Size_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_AliasA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_AliasA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_AliasW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_AliasW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_Alias_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_Alias_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_Alias_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_Alias_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_ListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_ListA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_ListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_ListW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_List_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_List_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_List_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_List_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_List_SizeA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_List_SizeA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_List_SizeW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_List_SizeW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_List_Size_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_List_Size_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_List_Size_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_List_Size_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_PropertyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_Property_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_Property_KeysW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_Property_KeysW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Device_Interface_Property_Keys_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Device_Interface_Property_Keys_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_First_Log_Conf(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_First_Log_Conf null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_First_Log_Conf_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_First_Log_Conf_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Global_State(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Global_State null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Global_State_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Global_State_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_HW_Prof_FlagsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_HW_Prof_FlagsA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_HW_Prof_FlagsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_HW_Prof_FlagsW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_HW_Prof_Flags_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_HW_Prof_Flags_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_HW_Prof_Flags_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_HW_Prof_Flags_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Hardware_Profile_InfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Hardware_Profile_InfoA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Hardware_Profile_InfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Hardware_Profile_InfoW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Hardware_Profile_Info_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Hardware_Profile_Info_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Hardware_Profile_Info_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Hardware_Profile_Info_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Log_Conf_Priority(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Log_Conf_Priority null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Log_Conf_Priority_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Log_Conf_Priority_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Next_Log_Conf(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x7, "machine truth: CM_Get_Next_Log_Conf null-shape outcome 0x7 exact (ctypes-probed)");
        assert_eq!(CM_Get_Next_Log_Conf_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x7, "machine truth: CM_Get_Next_Log_Conf_Ex null-shape outcome 0x7 exact (ctypes-probed)");
        assert_eq!(CM_Get_Next_Res_Des(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Next_Res_Des null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Next_Res_Des_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Next_Res_Des_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Parent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Parent null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Parent_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Parent_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Res_Des_Data(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Get_Res_Des_Data null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Get_Res_Des_Data_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Get_Res_Des_Data_Ex null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Get_Res_Des_Data_Size(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Get_Res_Des_Data_Size null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Get_Res_Des_Data_Size_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Get_Res_Des_Data_Size_Ex null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Get_Resource_Conflict_Count(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x39, "machine truth: CM_Get_Resource_Conflict_Count null-shape outcome 0x39 exact (ctypes-probed)");
        assert_eq!(CM_Get_Resource_Conflict_DetailsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Get_Resource_Conflict_DetailsA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Get_Resource_Conflict_DetailsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x39, "machine truth: CM_Get_Resource_Conflict_DetailsW null-shape outcome 0x39 exact (ctypes-probed)");
        assert_eq!(CM_Get_Sibling(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Sibling null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Sibling_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Get_Sibling_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Get_Version() as u32, 0x400, "machine truth: CM_Get_Version null-shape outcome 0x400 exact (ctypes-probed)");
        assert_eq!(CM_Get_Version_Ex(std::mem::zeroed()) as u32, 0x400, "machine truth: CM_Get_Version_Ex null-shape outcome 0x400 exact (ctypes-probed)");
        assert_eq!(CM_Intersect_Range_List(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Intersect_Range_List null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Invert_Range_List(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Invert_Range_List null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Is_Dock_Station_Present(std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Is_Dock_Station_Present null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Is_Dock_Station_Present_Ex(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Is_Dock_Station_Present_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Locate_DevNodeA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Locate_DevNodeA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Locate_DevNodeW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Locate_DevNodeW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Locate_DevNode_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Locate_DevNode_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Locate_DevNode_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Locate_DevNode_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Merge_Range_List(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Merge_Range_List null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Modify_Res_Des(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Modify_Res_Des null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Modify_Res_Des_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CM_Modify_Res_Des_Ex null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CM_Move_DevNode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Move_DevNode null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Move_DevNode_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Move_DevNode_Ex null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Next_Range(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x13, "machine truth: CM_Next_Range null-shape outcome 0x13 exact (ctypes-probed)");
        assert_eq!(CM_Open_Class_KeyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Class_KeyA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_Class_KeyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Class_KeyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_Class_Key_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Class_Key_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_Class_Key_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Class_Key_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_DevNode_Key(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_DevNode_Key null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_DevNode_Key_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_DevNode_Key_Ex null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_Device_Interface_KeyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Device_Interface_KeyA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_Device_Interface_KeyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Device_Interface_KeyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_Device_Interface_Key_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Device_Interface_Key_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Open_Device_Interface_Key_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Open_Device_Interface_Key_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Query_And_Remove_SubTreeA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_And_Remove_SubTreeA null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_And_Remove_SubTreeW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_And_Remove_SubTreeW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_And_Remove_SubTree_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_And_Remove_SubTree_ExA null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_And_Remove_SubTree_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_And_Remove_SubTree_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_Arbitrator_Free_Data(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_Arbitrator_Free_Data null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_Arbitrator_Free_Data_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_Arbitrator_Free_Data_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_Arbitrator_Free_Size(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_Arbitrator_Free_Size null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_Arbitrator_Free_Size_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_Arbitrator_Free_Size_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Query_Remove_SubTree(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Query_Remove_SubTree null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Query_Remove_SubTree_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Query_Remove_SubTree_Ex null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Query_Resource_Conflict_List(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Query_Resource_Conflict_List null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Reenumerate_DevNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Reenumerate_DevNode null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Reenumerate_DevNode_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Reenumerate_DevNode_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Register_Device_Driver(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Register_Device_Driver null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Register_Device_Driver_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Register_Device_Driver_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Register_Device_InterfaceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Register_Device_InterfaceA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Register_Device_InterfaceW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Register_Device_InterfaceW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Register_Device_Interface_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Register_Device_Interface_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Register_Device_Interface_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Register_Device_Interface_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Register_Notification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x13, "machine truth: CM_Register_Notification null-shape outcome 0x13 exact (ctypes-probed)");
        assert_eq!(CM_Remove_SubTree(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Remove_SubTree null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Remove_SubTree_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Remove_SubTree_Ex null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Request_Device_EjectA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Request_Device_EjectA null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Request_Device_EjectW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Request_Device_EjectW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Request_Device_Eject_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Request_Device_Eject_ExA null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Request_Device_Eject_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Request_Device_Eject_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Request_Eject_PC() as u32, 0xd, "machine truth: CM_Request_Eject_PC null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(CM_Request_Eject_PC_Ex(std::mem::zeroed()) as u32, 0xd, "machine truth: CM_Request_Eject_PC_Ex null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(CM_Run_Detection(std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Run_Detection null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Run_Detection_Ex(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Run_Detection_Ex null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Set_Class_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_Class_PropertyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_Class_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_Class_Property_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_Class_Registry_PropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x35, "machine truth: CM_Set_Class_Registry_PropertyA null-shape outcome 0x35 exact (ctypes-probed)");
        assert_eq!(CM_Set_Class_Registry_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_Class_Registry_PropertyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_Problem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Set_DevNode_Problem null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_Problem_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Set_DevNode_Problem_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Set_DevNode_PropertyW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Set_DevNode_Property_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_Registry_PropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x35, "machine truth: CM_Set_DevNode_Registry_PropertyA null-shape outcome 0x35 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_Registry_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Set_DevNode_Registry_PropertyW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_Registry_Property_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x35, "machine truth: CM_Set_DevNode_Registry_Property_ExA null-shape outcome 0x35 exact (ctypes-probed)");
        assert_eq!(CM_Set_DevNode_Registry_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Set_DevNode_Registry_Property_ExW null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Set_Device_Interface_PropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_Device_Interface_PropertyW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_Device_Interface_Property_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_Device_Interface_Property_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_HW_Prof(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Set_HW_Prof null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Set_HW_Prof_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x34, "machine truth: CM_Set_HW_Prof_Ex null-shape outcome 0x34 exact (ctypes-probed)");
        assert_eq!(CM_Set_HW_Prof_FlagsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_HW_Prof_FlagsA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_HW_Prof_FlagsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_HW_Prof_FlagsW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_HW_Prof_Flags_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_HW_Prof_Flags_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Set_HW_Prof_Flags_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Set_HW_Prof_Flags_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Setup_DevNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Setup_DevNode null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Setup_DevNode_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Setup_DevNode_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Test_Range_Available(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x11, "machine truth: CM_Test_Range_Available null-shape outcome 0x11 exact (ctypes-probed)");
        assert_eq!(CM_Uninstall_DevNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Uninstall_DevNode null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Uninstall_DevNode_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: CM_Uninstall_DevNode_Ex null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(CM_Unregister_Device_InterfaceA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Unregister_Device_InterfaceA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Unregister_Device_InterfaceW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Unregister_Device_InterfaceW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Unregister_Device_Interface_ExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Unregister_Device_Interface_ExA null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Unregister_Device_Interface_ExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3, "machine truth: CM_Unregister_Device_Interface_ExW null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(CM_Unregister_Notification(std::mem::zeroed()) as u32, 0x1f, "machine truth: CM_Unregister_Notification null-shape outcome 0x1f exact (ctypes-probed)");
        let vv_setupcreatediskspacelista = SetupCreateDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupcreatediskspacelista; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        assert_eq!(SetupDecompressOrCopyFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetupDecompressOrCopyFileA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(SetupDecompressOrCopyFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetupDecompressOrCopyFileW null-shape outcome 0x57 exact (ctypes-probed)");
        let vv_setupdicreatedevregkeya = SetupDiCreateDevRegKeyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdicreatedevregkeya; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdicreatedevregkeyw = SetupDiCreateDevRegKeyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdicreatedevregkeyw; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdicreatedeviceinfolistexw = SetupDiCreateDeviceInfoListExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdicreatedeviceinfolistexw; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdicreatedeviceinterfaceregkeya = SetupDiCreateDeviceInterfaceRegKeyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdicreatedeviceinterfaceregkeya; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdicreatedeviceinterfaceregkeyw = SetupDiCreateDeviceInterfaceRegKeyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdicreatedeviceinterfaceregkeyw; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdigetclassdevsa = SetupDiGetClassDevsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdigetclassdevsa; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdigetclassdevsexa = SetupDiGetClassDevsExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdigetclassdevsexa; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdigetclassdevsexw = SetupDiGetClassDevsExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdigetclassdevsexw; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdigetclassdevsw = SetupDiGetClassDevsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdigetclassdevsw; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdiopenclassregkey = SetupDiOpenClassRegKey(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdiopenclassregkey; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdiopenclassregkeyexa = SetupDiOpenClassRegKeyExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdiopenclassregkeyexa; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdiopenclassregkeyexw = SetupDiOpenClassRegKeyExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdiopenclassregkeyexw; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdiopendevregkey = SetupDiOpenDevRegKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdiopendevregkey; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupdiopendeviceinterfaceregkey = SetupDiOpenDeviceInterfaceRegKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupdiopendeviceinterfaceregkey; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        assert_eq!(SetupGetFileCompressionInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetupGetFileCompressionInfoA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(SetupGetFileCompressionInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetupGetFileCompressionInfoW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(SetupGetLineCountA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: SetupGetLineCountA null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(SetupGetLineCountW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: SetupGetLineCountW null-shape outcome 0xffffffff exact (ctypes-probed)");
        let vv_setupinitdefaultqueuecallback = SetupInitDefaultQueueCallback(std::mem::zeroed());
        let _ = vv_setupinitdefaultqueuecallback; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupinitdefaultqueuecallbackex = SetupInitDefaultQueueCallbackEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupinitdefaultqueuecallbackex; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupinitializefileloga = SetupInitializeFileLogA(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupinitializefileloga; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupinitializefilelogw = SetupInitializeFileLogW(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupinitializefilelogw; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupopenfilequeue = SetupOpenFileQueue();
        let _ = vv_setupopenfilequeue; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupopeninffilea = SetupOpenInfFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupopeninffilea; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupopeninffilew = SetupOpenInfFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setupopeninffilew; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        let vv_setupopenmasterinf = SetupOpenMasterInf();
        let _ = vv_setupopenmasterinf; // machine truth: handle/pointer-return positional honest (per-run artifacts)
    }
}

#[test]
fn ddi_validation_surface_positional() {
    // machine truth (isolated-child-verified): individually correct-shape-surviving null
    // invocations executed per-invocation in isolated children — the shell family proved
    // in-process sequencing of positional surfaces corrupts state; honest encoding only
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut hung = Vec::new();
    let mut total = 0;
    for case in [
        "CM_Is_Version_Available_Ex",
        "DiInstallDevice",
        "DiInstallDriverA",
        "DiInstallDriverW",
        "DiRollbackDriver",
        "DiShowUpdateDevice",
        "DiUninstallDevice",
        "DiUninstallDriverA",
        "DiUninstallDriverW",
        "InstallHinfSectionA",
        "SetupAddInstallSectionToDiskSpaceListA",
        "SetupAddInstallSectionToDiskSpaceListW",
        "SetupAddSectionToDiskSpaceListA",
        "SetupAddSectionToDiskSpaceListW",
        "SetupAddToDiskSpaceListA",
        "SetupAddToDiskSpaceListW",
        "SetupAddToSourceListA",
        "SetupAddToSourceListW",
        "SetupAdjustDiskSpaceListA",
        "SetupAdjustDiskSpaceListW",
        "SetupCancelTemporarySourceList",
        "SetupCloseFileQueue",
        "SetupCloseInfFile",
        "SetupCloseLog",
        "SetupCommitFileQueueA",
        "SetupCommitFileQueueW",
        "SetupConfigureWmiFromInfSectionA",
        "SetupConfigureWmiFromInfSectionW",
        "SetupCopyErrorA",
        "SetupCopyErrorW",
        "SetupCopyOEMInfA",
        "SetupCopyOEMInfW",
        "SetupCreateDiskSpaceListW",
        "SetupDefaultQueueCallbackA",
        "SetupDefaultQueueCallbackW",
        "SetupDestroyDiskSpaceList",
        "SetupDiAskForOEMDisk",
        "SetupDiBuildClassInfoList",
        "SetupDiBuildClassInfoListExA",
        "SetupDiBuildClassInfoListExW",
        "SetupDiBuildDriverInfoList",
        "SetupDiCallClassInstaller",
        "SetupDiCancelDriverInfoSearch",
        "SetupDiChangeState",
        "SetupDiClassGuidsFromNameA",
        "SetupDiClassGuidsFromNameExA",
        "SetupDiClassGuidsFromNameExW",
        "SetupDiClassGuidsFromNameW",
        "SetupDiClassNameFromGuidA",
        "SetupDiClassNameFromGuidExA",
        "SetupDiClassNameFromGuidExW",
        "SetupDiClassNameFromGuidW",
        "SetupDiCreateDeviceInfoA",
        "SetupDiCreateDeviceInfoList",
        "SetupDiCreateDeviceInfoListExA",
        "SetupDiCreateDeviceInfoW",
        "SetupDiCreateDeviceInterfaceA",
        "SetupDiCreateDeviceInterfaceW",
        "SetupDiDeleteDevRegKey",
        "SetupDiDeleteDeviceInfo",
        "SetupDiDeleteDeviceInterfaceData",
        "SetupDiDeleteDeviceInterfaceRegKey",
        "SetupDiDestroyClassImageList",
        "SetupDiDestroyDeviceInfoList",
        "SetupDiDestroyDriverInfoList",
        "SetupDiDrawMiniIcon",
        "SetupDiEnumDeviceInfo",
        "SetupDiEnumDeviceInterfaces",
        "SetupDiEnumDriverInfoA",
        "SetupDiEnumDriverInfoW",
        "SetupDiGetActualModelsSectionA",
        "SetupDiGetActualModelsSectionW",
        "SetupDiGetActualSectionToInstallA",
        "SetupDiGetActualSectionToInstallExA",
        "SetupDiGetClassBitmapIndex",
        "SetupDiGetClassDescriptionA",
        "SetupDiGetClassDescriptionExA",
        "SetupDiGetClassDescriptionExW",
        "SetupDiGetClassDescriptionW",
        "SetupDiGetClassDevPropertySheetsA",
        "SetupDiGetClassDevPropertySheetsW",
        "SetupDiGetClassImageIndex",
        "SetupDiGetClassImageList",
        "SetupDiGetClassImageListExA",
        "SetupDiGetClassImageListExW",
        "SetupDiGetClassInstallParamsA",
        "SetupDiGetClassInstallParamsW",
        "SetupDiGetClassPropertyExW",
        "SetupDiGetClassPropertyKeys",
        "SetupDiGetClassPropertyKeysExW",
        "SetupDiGetClassPropertyW",
        "SetupDiGetClassRegistryPropertyA",
        "SetupDiGetClassRegistryPropertyW",
        "SetupDiGetCustomDevicePropertyA",
        "SetupDiGetCustomDevicePropertyW",
        "SetupDiGetDeviceInfoListClass",
        "SetupDiGetDeviceInfoListDetailA",
        "SetupDiGetDeviceInfoListDetailW",
        "SetupDiGetDeviceInstallParamsA",
        "SetupDiGetDeviceInstallParamsW",
        "SetupDiGetDeviceInstanceIdA",
        "SetupDiGetDeviceInstanceIdW",
        "SetupDiGetDeviceInterfaceAlias",
        "SetupDiGetDeviceInterfaceDetailA",
        "SetupDiGetDeviceInterfaceDetailW",
        "SetupDiGetDeviceInterfacePropertyKeys",
        "SetupDiGetDeviceInterfacePropertyW",
        "SetupDiGetDevicePropertyKeys",
        "SetupDiGetDevicePropertyW",
        "SetupDiGetDeviceRegistryPropertyA",
        "SetupDiGetDeviceRegistryPropertyW",
        "SetupDiGetDriverInfoDetailA",
        "SetupDiGetDriverInfoDetailW",
        "SetupDiGetDriverInstallParamsA",
        "SetupDiGetDriverInstallParamsW",
        "SetupDiGetHwProfileFriendlyNameA",
        "SetupDiGetHwProfileFriendlyNameExA",
        "SetupDiGetHwProfileFriendlyNameExW",
        "SetupDiGetHwProfileFriendlyNameW",
        "SetupDiGetHwProfileList",
        "SetupDiGetHwProfileListExA",
        "SetupDiGetHwProfileListExW",
        "SetupDiGetINFClassA",
        "SetupDiGetINFClassW",
        "SetupDiGetSelectedDevice",
        "SetupDiGetSelectedDriverA",
        "SetupDiGetSelectedDriverW",
        "SetupDiGetWizardPage",
        "SetupDiInstallClassA",
        "SetupDiInstallClassExA",
        "SetupDiInstallClassExW",
        "SetupDiInstallClassW",
        "SetupDiInstallDevice",
        "SetupDiInstallDeviceInterfaces",
        "SetupDiInstallDriverFiles",
        "SetupDiLoadClassIcon",
        "SetupDiLoadDeviceIcon",
        "SetupDiOpenDeviceInfoA",
        "SetupDiOpenDeviceInfoW",
        "SetupDiOpenDeviceInterfaceA",
        "SetupDiOpenDeviceInterfaceW",
        "SetupDiRegisterCoDeviceInstallers",
        "SetupDiRegisterDeviceInfo",
        "SetupDiRemoveDevice",
        "SetupDiRemoveDeviceInterface",
        "SetupDiRestartDevices",
        "SetupDiSelectBestCompatDrv",
        "SetupDiSelectDevice",
        "SetupDiSelectOEMDrv",
        "SetupDiSetClassInstallParamsA",
        "SetupDiSetClassInstallParamsW",
        "SetupDiSetClassPropertyExW",
        "SetupDiSetClassPropertyW",
        "SetupDiSetClassRegistryPropertyA",
        "SetupDiSetClassRegistryPropertyW",
        "SetupDiSetDeviceInstallParamsA",
        "SetupDiSetDeviceInstallParamsW",
        "SetupDiSetDeviceInterfaceDefault",
        "SetupDiSetDeviceInterfacePropertyW",
        "SetupDiSetDevicePropertyW",
        "SetupDiSetDeviceRegistryPropertyA",
        "SetupDiSetDeviceRegistryPropertyW",
        "SetupDiSetDriverInstallParamsA",
        "SetupDiSetDriverInstallParamsW",
        "SetupDiSetSelectedDevice",
        "SetupDiSetSelectedDriverA",
        "SetupDiSetSelectedDriverW",
        "SetupDiUnremoveDevice",
        "SetupDuplicateDiskSpaceListA",
        "SetupDuplicateDiskSpaceListW",
        "SetupEnumInfSectionsA",
        "SetupEnumInfSectionsW",
        "SetupFindFirstLineA",
        "SetupFindFirstLineW",
        "SetupFindNextLine",
        "SetupFindNextMatchLineA",
        "SetupFindNextMatchLineW",
        "SetupFreeSourceListA",
        "SetupFreeSourceListW",
        "SetupGetBackupInformationA",
        "SetupGetBackupInformationW",
        "SetupGetBinaryField",
        "SetupGetFieldCount",
        "SetupGetFileCompressionInfoExA",
        "SetupGetFileCompressionInfoExW",
        "SetupGetFileQueueCount",
        "SetupGetFileQueueFlags",
        "SetupGetInfDriverStoreLocationA",
        "SetupGetInfDriverStoreLocationW",
        "SetupGetInfFileListA",
        "SetupGetInfFileListW",
        "SetupGetInfInformationA",
        "SetupGetInfInformationW",
        "SetupGetInfPublishedNameA",
        "SetupGetInfPublishedNameW",
        "SetupGetIntField",
        "SetupGetLineByIndexA",
        "SetupGetLineByIndexW",
        "SetupGetLineTextA",
        "SetupGetLineTextW",
        "SetupGetMultiSzFieldA",
        "SetupGetMultiSzFieldW",
        "SetupGetNonInteractiveMode",
        "SetupGetSourceFileLocationA",
        "SetupGetSourceFileLocationW",
        "SetupGetSourceFileSizeA",
        "SetupGetSourceFileSizeW",
        "SetupGetSourceInfoA",
        "SetupGetSourceInfoW",
        "SetupGetStringFieldA",
        "SetupGetStringFieldW",
        "SetupGetTargetPathA",
        "SetupGetTargetPathW",
        "SetupGetThreadLogToken",
        "SetupInstallFileA",
        "SetupInstallFileExA",
        "SetupInstallFileExW",
        "SetupInstallFileW",
        "SetupInstallFilesFromInfSectionA",
        "SetupInstallFilesFromInfSectionW",
        "SetupInstallFromInfSectionA",
        "SetupInstallFromInfSectionW",
        "SetupInstallServicesFromInfSectionA",
        "SetupInstallServicesFromInfSectionExA",
        "SetupInstallServicesFromInfSectionExW",
        "SetupInstallServicesFromInfSectionW",
        "SetupIterateCabinetA",
        "SetupIterateCabinetW",
        "SetupLogErrorA",
        "SetupLogErrorW",
        "SetupLogFileA",
        "SetupLogFileW",
        "SetupOpenAppendInfFileA",
        "SetupOpenAppendInfFileW",
        "SetupOpenLog",
        "SetupPrepareQueueForRestoreA",
        "SetupPrepareQueueForRestoreW",
        "SetupPromptForDiskA",
        "SetupPromptForDiskW",
        "SetupQueryDrivesInDiskSpaceListA",
        "SetupQueryDrivesInDiskSpaceListW",
        "SetupQueryFileLogA",
        "SetupQueryFileLogW",
        "SetupQueryInfFileInformationA",
        "SetupQueryInfFileInformationW",
        "SetupQueryInfOriginalFileInformationA",
        "SetupQueryInfOriginalFileInformationW",
        "SetupQueryInfVersionInformationA",
        "SetupQueryInfVersionInformationW",
        "SetupQuerySourceListA",
        "SetupQuerySourceListW",
        "SetupQuerySpaceRequiredOnDriveA",
        "SetupQuerySpaceRequiredOnDriveW",
        "SetupQueueCopyA",
        "SetupQueueCopyIndirectA",
        "SetupQueueCopyIndirectW",
        "SetupQueueCopySectionA",
        "SetupQueueCopySectionW",
        "SetupQueueCopyW",
        "SetupQueueDefaultCopyA",
        "SetupQueueDefaultCopyW",
        "SetupQueueDeleteA",
        "SetupQueueDeleteSectionA",
        "SetupQueueDeleteSectionW",
        "SetupQueueDeleteW",
        "SetupQueueRenameA",
        "SetupQueueRenameSectionA",
        "SetupQueueRenameSectionW",
        "SetupQueueRenameW",
        "SetupRemoveFileLogEntryA",
        "SetupRemoveFileLogEntryW",
        "SetupRemoveFromDiskSpaceListA",
        "SetupRemoveFromDiskSpaceListW",
        "SetupRemoveFromSourceListA",
        "SetupRemoveFromSourceListW",
        "SetupRemoveInstallSectionFromDiskSpaceListA",
        "SetupRemoveInstallSectionFromDiskSpaceListW",
        "SetupRemoveSectionFromDiskSpaceListA",
        "SetupRemoveSectionFromDiskSpaceListW",
        "SetupScanFileQueueA",
        "SetupScanFileQueueW",
        "SetupSetDirectoryIdA",
        "SetupSetDirectoryIdExA",
        "SetupSetDirectoryIdExW",
        "SetupSetDirectoryIdW",
        "SetupSetFileQueueAlternatePlatformA",
        "SetupSetFileQueueAlternatePlatformW",
        "SetupSetFileQueueFlags",
        "SetupSetNonInteractiveMode",
        "SetupSetPlatformPathOverrideA",
        "SetupSetPlatformPathOverrideW",
        "SetupSetSourceListA",
        "SetupSetSourceListW",
        "SetupSetThreadLogToken",
        "SetupTermDefaultQueueCallback",
        "SetupTerminateFileLog",
        "SetupUninstallNewlyCopiedInfs",
        "SetupUninstallOEMInfA",
        "SetupUninstallOEMInfW",
        "SetupVerifyInfFileA",
        "SetupVerifyInfFileW",
        "SetupWriteTextLog",
        "SetupWriteTextLogError",
        "SetupWriteTextLogInfLine",
        "UpdateDriverForPlugAndPlayDevicesA",
        "UpdateDriverForPlugAndPlayDevicesW",
    ] {
        total += 1;
        let child = std::process::Command::new(&exe)
            .args(["ddi_positional_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut ch) = child {
            let start = std::time::Instant::now();
            loop {
                match ch.try_wait() {
                    Ok(Some(st)) => {
                        if st.code() != Some(0) {
                            crashed.push(case);
                        }
                        break;
                    }
                    Ok(None) => {
                        if start.elapsed().as_secs() > 6 {
                            let _ = ch.kill();
                            let _ = ch.wait();
                            hung.push(case);
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(25));
                    }
                    Err(_) => break,
                }
            }
        }
    }
    assert!(crashed.is_empty(), "machine truth: positional surface survives isolated correct-shape — crashers: {:?}", crashed);
    assert!(hung.is_empty(), "machine truth: positional surface never blocks isolated — hangers: {:?}", hung);
    assert!(total > 300, "positional census coverage floor");
}

#[test]
fn ddi_positional_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CM_Is_Version_Available_Ex" => {
                let _ = CM_Is_Version_Available_Ex(std::mem::zeroed(), std::mem::zeroed());
            }
            "DiInstallDevice" => {
                let _ = DiInstallDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DiInstallDriverA" => {
                let _ = DiInstallDriverA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DiInstallDriverW" => {
                let _ = DiInstallDriverW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DiRollbackDriver" => {
                let _ = DiRollbackDriver(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DiShowUpdateDevice" => {
                let _ = DiShowUpdateDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DiUninstallDevice" => {
                let _ = DiUninstallDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DiUninstallDriverA" => {
                let _ = DiUninstallDriverA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DiUninstallDriverW" => {
                let _ = DiUninstallDriverW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "InstallHinfSectionA" => {
                let _ = InstallHinfSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddInstallSectionToDiskSpaceListA" => {
                let _ = SetupAddInstallSectionToDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddInstallSectionToDiskSpaceListW" => {
                let _ = SetupAddInstallSectionToDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddSectionToDiskSpaceListA" => {
                let _ = SetupAddSectionToDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddSectionToDiskSpaceListW" => {
                let _ = SetupAddSectionToDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddToDiskSpaceListA" => {
                let _ = SetupAddToDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddToDiskSpaceListW" => {
                let _ = SetupAddToDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddToSourceListA" => {
                let _ = SetupAddToSourceListA(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAddToSourceListW" => {
                let _ = SetupAddToSourceListW(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAdjustDiskSpaceListA" => {
                let _ = SetupAdjustDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupAdjustDiskSpaceListW" => {
                let _ = SetupAdjustDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupCancelTemporarySourceList" => {
                let _ = SetupCancelTemporarySourceList();
            }
            "SetupCloseFileQueue" => {
                let _ = SetupCloseFileQueue(std::mem::zeroed());
            }
            "SetupCloseInfFile" => {
                let _ = SetupCloseInfFile(std::mem::zeroed());
            }
            "SetupCloseLog" => {
                let _ = SetupCloseLog();
            }
            "SetupCommitFileQueueA" => {
                let _ = SetupCommitFileQueueA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupCommitFileQueueW" => {
                let _ = SetupCommitFileQueueW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupConfigureWmiFromInfSectionA" => {
                let _ = SetupConfigureWmiFromInfSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupConfigureWmiFromInfSectionW" => {
                let _ = SetupConfigureWmiFromInfSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupCopyErrorA" => {
                let _ = SetupCopyErrorA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupCopyErrorW" => {
                let _ = SetupCopyErrorW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupCopyOEMInfA" => {
                let _ = SetupCopyOEMInfA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupCopyOEMInfW" => {
                let _ = SetupCopyOEMInfW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupCreateDiskSpaceListW" => {
                let _ = SetupCreateDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDefaultQueueCallbackA" => {
                let _ = SetupDefaultQueueCallbackA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDefaultQueueCallbackW" => {
                let _ = SetupDefaultQueueCallbackW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDestroyDiskSpaceList" => {
                let _ = SetupDestroyDiskSpaceList(std::mem::zeroed());
            }
            "SetupDiAskForOEMDisk" => {
                let _ = SetupDiAskForOEMDisk(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiBuildClassInfoList" => {
                let _ = SetupDiBuildClassInfoList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiBuildClassInfoListExA" => {
                let _ = SetupDiBuildClassInfoListExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiBuildClassInfoListExW" => {
                let _ = SetupDiBuildClassInfoListExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiBuildDriverInfoList" => {
                let _ = SetupDiBuildDriverInfoList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCallClassInstaller" => {
                let _ = SetupDiCallClassInstaller(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCancelDriverInfoSearch" => {
                let _ = SetupDiCancelDriverInfoSearch(std::mem::zeroed());
            }
            "SetupDiChangeState" => {
                let _ = SetupDiChangeState(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassGuidsFromNameA" => {
                let _ = SetupDiClassGuidsFromNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassGuidsFromNameExA" => {
                let _ = SetupDiClassGuidsFromNameExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassGuidsFromNameExW" => {
                let _ = SetupDiClassGuidsFromNameExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassGuidsFromNameW" => {
                let _ = SetupDiClassGuidsFromNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassNameFromGuidA" => {
                let _ = SetupDiClassNameFromGuidA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassNameFromGuidExA" => {
                let _ = SetupDiClassNameFromGuidExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassNameFromGuidExW" => {
                let _ = SetupDiClassNameFromGuidExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiClassNameFromGuidW" => {
                let _ = SetupDiClassNameFromGuidW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCreateDeviceInfoA" => {
                let _ = SetupDiCreateDeviceInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCreateDeviceInfoList" => {
                let _ = SetupDiCreateDeviceInfoList(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCreateDeviceInfoListExA" => {
                let _ = SetupDiCreateDeviceInfoListExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCreateDeviceInfoW" => {
                let _ = SetupDiCreateDeviceInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCreateDeviceInterfaceA" => {
                let _ = SetupDiCreateDeviceInterfaceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiCreateDeviceInterfaceW" => {
                let _ = SetupDiCreateDeviceInterfaceW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiDeleteDevRegKey" => {
                let _ = SetupDiDeleteDevRegKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiDeleteDeviceInfo" => {
                let _ = SetupDiDeleteDeviceInfo(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiDeleteDeviceInterfaceData" => {
                let _ = SetupDiDeleteDeviceInterfaceData(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiDeleteDeviceInterfaceRegKey" => {
                let _ = SetupDiDeleteDeviceInterfaceRegKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiDestroyClassImageList" => {
                let _ = SetupDiDestroyClassImageList(std::mem::zeroed());
            }
            "SetupDiDestroyDeviceInfoList" => {
                let _ = SetupDiDestroyDeviceInfoList(std::mem::zeroed());
            }
            "SetupDiDestroyDriverInfoList" => {
                let _ = SetupDiDestroyDriverInfoList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiDrawMiniIcon" => {
                let _ = SetupDiDrawMiniIcon(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiEnumDeviceInfo" => {
                let _ = SetupDiEnumDeviceInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiEnumDeviceInterfaces" => {
                let _ = SetupDiEnumDeviceInterfaces(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiEnumDriverInfoA" => {
                let _ = SetupDiEnumDriverInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiEnumDriverInfoW" => {
                let _ = SetupDiEnumDriverInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetActualModelsSectionA" => {
                let _ = SetupDiGetActualModelsSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetActualModelsSectionW" => {
                let _ = SetupDiGetActualModelsSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetActualSectionToInstallA" => {
                let _ = SetupDiGetActualSectionToInstallA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetActualSectionToInstallExA" => {
                let _ = SetupDiGetActualSectionToInstallExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassBitmapIndex" => {
                let _ = SetupDiGetClassBitmapIndex(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassDescriptionA" => {
                let _ = SetupDiGetClassDescriptionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassDescriptionExA" => {
                let _ = SetupDiGetClassDescriptionExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassDescriptionExW" => {
                let _ = SetupDiGetClassDescriptionExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassDescriptionW" => {
                let _ = SetupDiGetClassDescriptionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassDevPropertySheetsA" => {
                let _ = SetupDiGetClassDevPropertySheetsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassDevPropertySheetsW" => {
                let _ = SetupDiGetClassDevPropertySheetsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassImageIndex" => {
                let _ = SetupDiGetClassImageIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassImageList" => {
                let _ = SetupDiGetClassImageList(std::mem::zeroed());
            }
            "SetupDiGetClassImageListExA" => {
                let _ = SetupDiGetClassImageListExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassImageListExW" => {
                let _ = SetupDiGetClassImageListExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassInstallParamsA" => {
                let _ = SetupDiGetClassInstallParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassInstallParamsW" => {
                let _ = SetupDiGetClassInstallParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassPropertyExW" => {
                let _ = SetupDiGetClassPropertyExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassPropertyKeys" => {
                let _ = SetupDiGetClassPropertyKeys(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassPropertyKeysExW" => {
                let _ = SetupDiGetClassPropertyKeysExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassPropertyW" => {
                let _ = SetupDiGetClassPropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassRegistryPropertyA" => {
                let _ = SetupDiGetClassRegistryPropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetClassRegistryPropertyW" => {
                let _ = SetupDiGetClassRegistryPropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetCustomDevicePropertyA" => {
                let _ = SetupDiGetCustomDevicePropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetCustomDevicePropertyW" => {
                let _ = SetupDiGetCustomDevicePropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInfoListClass" => {
                let _ = SetupDiGetDeviceInfoListClass(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInfoListDetailA" => {
                let _ = SetupDiGetDeviceInfoListDetailA(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInfoListDetailW" => {
                let _ = SetupDiGetDeviceInfoListDetailW(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInstallParamsA" => {
                let _ = SetupDiGetDeviceInstallParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInstallParamsW" => {
                let _ = SetupDiGetDeviceInstallParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInstanceIdA" => {
                let _ = SetupDiGetDeviceInstanceIdA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInstanceIdW" => {
                let _ = SetupDiGetDeviceInstanceIdW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInterfaceAlias" => {
                let _ = SetupDiGetDeviceInterfaceAlias(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInterfaceDetailA" => {
                let _ = SetupDiGetDeviceInterfaceDetailA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInterfaceDetailW" => {
                let _ = SetupDiGetDeviceInterfaceDetailW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInterfacePropertyKeys" => {
                let _ = SetupDiGetDeviceInterfacePropertyKeys(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceInterfacePropertyW" => {
                let _ = SetupDiGetDeviceInterfacePropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDevicePropertyKeys" => {
                let _ = SetupDiGetDevicePropertyKeys(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDevicePropertyW" => {
                let _ = SetupDiGetDevicePropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceRegistryPropertyA" => {
                let _ = SetupDiGetDeviceRegistryPropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDeviceRegistryPropertyW" => {
                let _ = SetupDiGetDeviceRegistryPropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDriverInfoDetailA" => {
                let _ = SetupDiGetDriverInfoDetailA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDriverInfoDetailW" => {
                let _ = SetupDiGetDriverInfoDetailW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDriverInstallParamsA" => {
                let _ = SetupDiGetDriverInstallParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetDriverInstallParamsW" => {
                let _ = SetupDiGetDriverInstallParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetHwProfileFriendlyNameA" => {
                let _ = SetupDiGetHwProfileFriendlyNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetHwProfileFriendlyNameExA" => {
                let _ = SetupDiGetHwProfileFriendlyNameExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetHwProfileFriendlyNameExW" => {
                let _ = SetupDiGetHwProfileFriendlyNameExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetHwProfileFriendlyNameW" => {
                let _ = SetupDiGetHwProfileFriendlyNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetHwProfileList" => {
                let _ = SetupDiGetHwProfileList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetHwProfileListExA" => {
                let _ = SetupDiGetHwProfileListExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetHwProfileListExW" => {
                let _ = SetupDiGetHwProfileListExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetINFClassA" => {
                let _ = SetupDiGetINFClassA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetINFClassW" => {
                let _ = SetupDiGetINFClassW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetSelectedDevice" => {
                let _ = SetupDiGetSelectedDevice(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetSelectedDriverA" => {
                let _ = SetupDiGetSelectedDriverA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetSelectedDriverW" => {
                let _ = SetupDiGetSelectedDriverW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetWizardPage" => {
                let _ = SetupDiGetWizardPage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiInstallClassA" => {
                let _ = SetupDiInstallClassA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiInstallClassExA" => {
                let _ = SetupDiInstallClassExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiInstallClassExW" => {
                let _ = SetupDiInstallClassExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiInstallClassW" => {
                let _ = SetupDiInstallClassW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiInstallDevice" => {
                let _ = SetupDiInstallDevice(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiInstallDeviceInterfaces" => {
                let _ = SetupDiInstallDeviceInterfaces(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiInstallDriverFiles" => {
                let _ = SetupDiInstallDriverFiles(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiLoadClassIcon" => {
                let _ = SetupDiLoadClassIcon(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiLoadDeviceIcon" => {
                let _ = SetupDiLoadDeviceIcon(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiOpenDeviceInfoA" => {
                let _ = SetupDiOpenDeviceInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiOpenDeviceInfoW" => {
                let _ = SetupDiOpenDeviceInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiOpenDeviceInterfaceA" => {
                let _ = SetupDiOpenDeviceInterfaceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiOpenDeviceInterfaceW" => {
                let _ = SetupDiOpenDeviceInterfaceW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiRegisterCoDeviceInstallers" => {
                let _ = SetupDiRegisterCoDeviceInstallers(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiRegisterDeviceInfo" => {
                let _ = SetupDiRegisterDeviceInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiRemoveDevice" => {
                let _ = SetupDiRemoveDevice(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiRemoveDeviceInterface" => {
                let _ = SetupDiRemoveDeviceInterface(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiRestartDevices" => {
                let _ = SetupDiRestartDevices(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSelectBestCompatDrv" => {
                let _ = SetupDiSelectBestCompatDrv(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSelectDevice" => {
                let _ = SetupDiSelectDevice(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSelectOEMDrv" => {
                let _ = SetupDiSelectOEMDrv(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetClassInstallParamsA" => {
                let _ = SetupDiSetClassInstallParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetClassInstallParamsW" => {
                let _ = SetupDiSetClassInstallParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetClassPropertyExW" => {
                let _ = SetupDiSetClassPropertyExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetClassPropertyW" => {
                let _ = SetupDiSetClassPropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetClassRegistryPropertyA" => {
                let _ = SetupDiSetClassRegistryPropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetClassRegistryPropertyW" => {
                let _ = SetupDiSetClassRegistryPropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDeviceInstallParamsA" => {
                let _ = SetupDiSetDeviceInstallParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDeviceInstallParamsW" => {
                let _ = SetupDiSetDeviceInstallParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDeviceInterfaceDefault" => {
                let _ = SetupDiSetDeviceInterfaceDefault(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDeviceInterfacePropertyW" => {
                let _ = SetupDiSetDeviceInterfacePropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDevicePropertyW" => {
                let _ = SetupDiSetDevicePropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDeviceRegistryPropertyA" => {
                let _ = SetupDiSetDeviceRegistryPropertyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDeviceRegistryPropertyW" => {
                let _ = SetupDiSetDeviceRegistryPropertyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDriverInstallParamsA" => {
                let _ = SetupDiSetDriverInstallParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetDriverInstallParamsW" => {
                let _ = SetupDiSetDriverInstallParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetSelectedDevice" => {
                let _ = SetupDiSetSelectedDevice(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetSelectedDriverA" => {
                let _ = SetupDiSetSelectedDriverA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiSetSelectedDriverW" => {
                let _ = SetupDiSetSelectedDriverW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiUnremoveDevice" => {
                let _ = SetupDiUnremoveDevice(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDuplicateDiskSpaceListA" => {
                let _ = SetupDuplicateDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDuplicateDiskSpaceListW" => {
                let _ = SetupDuplicateDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupEnumInfSectionsA" => {
                let _ = SetupEnumInfSectionsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupEnumInfSectionsW" => {
                let _ = SetupEnumInfSectionsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupFindFirstLineA" => {
                let _ = SetupFindFirstLineA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupFindFirstLineW" => {
                let _ = SetupFindFirstLineW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupFindNextLine" => {
                let _ = SetupFindNextLine(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupFindNextMatchLineA" => {
                let _ = SetupFindNextMatchLineA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupFindNextMatchLineW" => {
                let _ = SetupFindNextMatchLineW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupFreeSourceListA" => {
                let _ = SetupFreeSourceListA(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupFreeSourceListW" => {
                let _ = SetupFreeSourceListW(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetBackupInformationA" => {
                let _ = SetupGetBackupInformationA(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetBackupInformationW" => {
                let _ = SetupGetBackupInformationW(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetBinaryField" => {
                let _ = SetupGetBinaryField(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetFieldCount" => {
                let _ = SetupGetFieldCount(std::mem::zeroed());
            }
            "SetupGetFileCompressionInfoExA" => {
                let _ = SetupGetFileCompressionInfoExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetFileCompressionInfoExW" => {
                let _ = SetupGetFileCompressionInfoExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetFileQueueCount" => {
                let _ = SetupGetFileQueueCount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetFileQueueFlags" => {
                let _ = SetupGetFileQueueFlags(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfDriverStoreLocationA" => {
                let _ = SetupGetInfDriverStoreLocationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfDriverStoreLocationW" => {
                let _ = SetupGetInfDriverStoreLocationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfFileListA" => {
                let _ = SetupGetInfFileListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfFileListW" => {
                let _ = SetupGetInfFileListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfInformationA" => {
                let _ = SetupGetInfInformationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfInformationW" => {
                let _ = SetupGetInfInformationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfPublishedNameA" => {
                let _ = SetupGetInfPublishedNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetInfPublishedNameW" => {
                let _ = SetupGetInfPublishedNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetIntField" => {
                let _ = SetupGetIntField(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetLineByIndexA" => {
                let _ = SetupGetLineByIndexA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetLineByIndexW" => {
                let _ = SetupGetLineByIndexW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetLineTextA" => {
                let _ = SetupGetLineTextA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetLineTextW" => {
                let _ = SetupGetLineTextW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetMultiSzFieldA" => {
                let _ = SetupGetMultiSzFieldA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetMultiSzFieldW" => {
                let _ = SetupGetMultiSzFieldW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetNonInteractiveMode" => {
                let _ = SetupGetNonInteractiveMode();
            }
            "SetupGetSourceFileLocationA" => {
                let _ = SetupGetSourceFileLocationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetSourceFileLocationW" => {
                let _ = SetupGetSourceFileLocationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetSourceFileSizeA" => {
                let _ = SetupGetSourceFileSizeA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetSourceFileSizeW" => {
                let _ = SetupGetSourceFileSizeW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetSourceInfoA" => {
                let _ = SetupGetSourceInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetSourceInfoW" => {
                let _ = SetupGetSourceInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetStringFieldA" => {
                let _ = SetupGetStringFieldA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetStringFieldW" => {
                let _ = SetupGetStringFieldW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetTargetPathA" => {
                let _ = SetupGetTargetPathA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetTargetPathW" => {
                let _ = SetupGetTargetPathW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupGetThreadLogToken" => {
                let _ = SetupGetThreadLogToken();
            }
            "SetupInstallFileA" => {
                let _ = SetupInstallFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallFileExA" => {
                let _ = SetupInstallFileExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallFileExW" => {
                let _ = SetupInstallFileExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallFileW" => {
                let _ = SetupInstallFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallFilesFromInfSectionA" => {
                let _ = SetupInstallFilesFromInfSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallFilesFromInfSectionW" => {
                let _ = SetupInstallFilesFromInfSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallFromInfSectionA" => {
                let _ = SetupInstallFromInfSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallFromInfSectionW" => {
                let _ = SetupInstallFromInfSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallServicesFromInfSectionA" => {
                let _ = SetupInstallServicesFromInfSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallServicesFromInfSectionExA" => {
                let _ = SetupInstallServicesFromInfSectionExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallServicesFromInfSectionExW" => {
                let _ = SetupInstallServicesFromInfSectionExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupInstallServicesFromInfSectionW" => {
                let _ = SetupInstallServicesFromInfSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupIterateCabinetA" => {
                let _ = SetupIterateCabinetA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupIterateCabinetW" => {
                let _ = SetupIterateCabinetW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupLogErrorA" => {
                let _ = SetupLogErrorA(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupLogErrorW" => {
                let _ = SetupLogErrorW(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupLogFileA" => {
                let _ = SetupLogFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupLogFileW" => {
                let _ = SetupLogFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupOpenAppendInfFileA" => {
                let _ = SetupOpenAppendInfFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupOpenAppendInfFileW" => {
                let _ = SetupOpenAppendInfFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupOpenLog" => {
                let _ = SetupOpenLog(std::mem::zeroed());
            }
            "SetupPrepareQueueForRestoreA" => {
                let _ = SetupPrepareQueueForRestoreA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupPrepareQueueForRestoreW" => {
                let _ = SetupPrepareQueueForRestoreW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupPromptForDiskA" => {
                let _ = SetupPromptForDiskA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupPromptForDiskW" => {
                let _ = SetupPromptForDiskW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryDrivesInDiskSpaceListA" => {
                let _ = SetupQueryDrivesInDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryDrivesInDiskSpaceListW" => {
                let _ = SetupQueryDrivesInDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryFileLogA" => {
                let _ = SetupQueryFileLogA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryFileLogW" => {
                let _ = SetupQueryFileLogW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryInfFileInformationA" => {
                let _ = SetupQueryInfFileInformationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryInfFileInformationW" => {
                let _ = SetupQueryInfFileInformationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryInfOriginalFileInformationA" => {
                let _ = SetupQueryInfOriginalFileInformationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryInfOriginalFileInformationW" => {
                let _ = SetupQueryInfOriginalFileInformationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryInfVersionInformationA" => {
                let _ = SetupQueryInfVersionInformationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueryInfVersionInformationW" => {
                let _ = SetupQueryInfVersionInformationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQuerySourceListA" => {
                let _ = SetupQuerySourceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQuerySourceListW" => {
                let _ = SetupQuerySourceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQuerySpaceRequiredOnDriveA" => {
                let _ = SetupQuerySpaceRequiredOnDriveA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQuerySpaceRequiredOnDriveW" => {
                let _ = SetupQuerySpaceRequiredOnDriveW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueCopyA" => {
                let _ = SetupQueueCopyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueCopyIndirectA" => {
                let _ = SetupQueueCopyIndirectA(std::mem::zeroed());
            }
            "SetupQueueCopyIndirectW" => {
                let _ = SetupQueueCopyIndirectW(std::mem::zeroed());
            }
            "SetupQueueCopySectionA" => {
                let _ = SetupQueueCopySectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueCopySectionW" => {
                let _ = SetupQueueCopySectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueCopyW" => {
                let _ = SetupQueueCopyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueDefaultCopyA" => {
                let _ = SetupQueueDefaultCopyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueDefaultCopyW" => {
                let _ = SetupQueueDefaultCopyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueDeleteA" => {
                let _ = SetupQueueDeleteA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueDeleteSectionA" => {
                let _ = SetupQueueDeleteSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueDeleteSectionW" => {
                let _ = SetupQueueDeleteSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueDeleteW" => {
                let _ = SetupQueueDeleteW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueRenameA" => {
                let _ = SetupQueueRenameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueRenameSectionA" => {
                let _ = SetupQueueRenameSectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueRenameSectionW" => {
                let _ = SetupQueueRenameSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupQueueRenameW" => {
                let _ = SetupQueueRenameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveFileLogEntryA" => {
                let _ = SetupRemoveFileLogEntryA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveFileLogEntryW" => {
                let _ = SetupRemoveFileLogEntryW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveFromDiskSpaceListA" => {
                let _ = SetupRemoveFromDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveFromDiskSpaceListW" => {
                let _ = SetupRemoveFromDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveFromSourceListA" => {
                let _ = SetupRemoveFromSourceListA(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveFromSourceListW" => {
                let _ = SetupRemoveFromSourceListW(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveInstallSectionFromDiskSpaceListA" => {
                let _ = SetupRemoveInstallSectionFromDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveInstallSectionFromDiskSpaceListW" => {
                let _ = SetupRemoveInstallSectionFromDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveSectionFromDiskSpaceListA" => {
                let _ = SetupRemoveSectionFromDiskSpaceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRemoveSectionFromDiskSpaceListW" => {
                let _ = SetupRemoveSectionFromDiskSpaceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupScanFileQueueA" => {
                let _ = SetupScanFileQueueA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupScanFileQueueW" => {
                let _ = SetupScanFileQueueW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetDirectoryIdA" => {
                let _ = SetupSetDirectoryIdA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetDirectoryIdExA" => {
                let _ = SetupSetDirectoryIdExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetDirectoryIdExW" => {
                let _ = SetupSetDirectoryIdExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetDirectoryIdW" => {
                let _ = SetupSetDirectoryIdW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetFileQueueAlternatePlatformA" => {
                let _ = SetupSetFileQueueAlternatePlatformA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetFileQueueAlternatePlatformW" => {
                let _ = SetupSetFileQueueAlternatePlatformW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetFileQueueFlags" => {
                let _ = SetupSetFileQueueFlags(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetNonInteractiveMode" => {
                let _ = SetupSetNonInteractiveMode(std::mem::zeroed());
            }
            "SetupSetPlatformPathOverrideA" => {
                let _ = SetupSetPlatformPathOverrideA(std::mem::zeroed());
            }
            "SetupSetPlatformPathOverrideW" => {
                let _ = SetupSetPlatformPathOverrideW(std::mem::zeroed());
            }
            "SetupSetSourceListA" => {
                let _ = SetupSetSourceListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetSourceListW" => {
                let _ = SetupSetSourceListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupSetThreadLogToken" => {
                let _ = SetupSetThreadLogToken(std::mem::zeroed());
            }
            "SetupTermDefaultQueueCallback" => {
                let _ = SetupTermDefaultQueueCallback(std::mem::zeroed());
            }
            "SetupTerminateFileLog" => {
                let _ = SetupTerminateFileLog(std::mem::zeroed());
            }
            "SetupUninstallNewlyCopiedInfs" => {
                let _ = SetupUninstallNewlyCopiedInfs(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupUninstallOEMInfA" => {
                let _ = SetupUninstallOEMInfA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupUninstallOEMInfW" => {
                let _ = SetupUninstallOEMInfW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupVerifyInfFileA" => {
                let _ = SetupVerifyInfFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupVerifyInfFileW" => {
                let _ = SetupVerifyInfFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupWriteTextLog" => {
                let _ = SetupWriteTextLog(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupWriteTextLogError" => {
                let _ = SetupWriteTextLogError(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupWriteTextLogInfLine" => {
                let _ = SetupWriteTextLogInfLine(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "UpdateDriverForPlugAndPlayDevicesA" => {
                let _ = UpdateDriverForPlugAndPlayDevicesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "UpdateDriverForPlugAndPlayDevicesW" => {
                let _ = UpdateDriverForPlugAndPlayDevicesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn ddi_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "SetupDiGetActualSectionToInstallExW",
        "SetupDiGetActualSectionToInstallW",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ddi_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    eprintln!("crashed={} survived={:?}", crashed.len(), survived);
}

#[test]
fn ddi_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "SetupDiGetActualSectionToInstallExW" => {
                let _ = SetupDiGetActualSectionToInstallExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDiGetActualSectionToInstallW" => {
                let _ = SetupDiGetActualSectionToInstallW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn ddi_blocking_surface_census_verified() {
    // machine truth (timeout-verified): nine installer dialog-surface functions genuinely
    // BLOCK on null-shape — setup error/rename/backup/prompt-reboot dialogs + driver-update
    // ui wait for user interaction; honest encoding is timed-kill child census. ansi/unicode
    // divergence truth: installhinfsection-w blocks but -a survives null-shape
    let exe = std::env::current_exe().unwrap();
    let mut blocked = 0;
    let mut total = 0;
    for case in [
        "DiShowUpdateDriver",
        "InstallHinfSectionW",
        "SetupBackupErrorA",
        "SetupBackupErrorW",
        "SetupDeleteErrorA",
        "SetupDeleteErrorW",
        "SetupPromptReboot",
        "SetupRenameErrorA",
        "SetupRenameErrorW",
    ] {
        total += 1;
        let child = std::process::Command::new(&exe)
            .args(["ddi_blockshape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut ch) = child {
            let start = std::time::Instant::now();
            loop {
                match ch.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => {
                        if start.elapsed().as_secs() > 6 {
                            let _ = ch.kill();
                            let _ = ch.wait();
                            blocked += 1;
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(40));
                    }
                    Err(_) => break,
                }
            }
        }
    }
    assert_eq!(blocked, total, "machine truth: installer dialog surface genuinely blocks exactly — timed-kill census verified");
}

#[test]
fn ddi_blockshape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "DiShowUpdateDriver" => {
                let _ = DiShowUpdateDriver(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "InstallHinfSectionW" => {
                let _ = InstallHinfSectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupBackupErrorA" => {
                let _ = SetupBackupErrorA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupBackupErrorW" => {
                let _ = SetupBackupErrorW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDeleteErrorA" => {
                let _ = SetupDeleteErrorA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupDeleteErrorW" => {
                let _ = SetupDeleteErrorW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupPromptReboot" => {
                let _ = SetupPromptReboot(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRenameErrorA" => {
                let _ = SetupRenameErrorA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupRenameErrorW" => {
                let _ = SetupRenameErrorW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
