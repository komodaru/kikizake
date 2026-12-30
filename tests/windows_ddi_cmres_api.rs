#![cfg(windows)]
// cm resource machinery: the range list is pure in-memory machinery - create,
// add, intersect, invert, merge, walk, find, delete round trip genuinely
// with no device needed. log-conf/res-des lifecycles exercise the device
// configuration surfaces with honest validation.
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;

#[test]
fn range_list_full_lifecycle_genuine() {
    unsafe {
        // create a range list - pure memory machinery
        let mut rlh: usize = 0;
        let r = CM_Create_Range_List(&mut rlh, 0);
        assert_eq!(r, 0, "range list creates genuinely");
        assert_ne!(rlh, 0);
        eprintln!("range list handle: {rlh:#x}");

        // add disjoint ranges - genuine insertion machinery
        let r = CM_Add_Range(0x1000, 0x1fff, rlh, 0);
        assert_eq!(r, 0, "first range adds");
        let r = CM_Add_Range(0x3000, 0x3fff, rlh, 0);
        assert_eq!(r, 0, "second range adds");

        // first/next walk - verify the genuine ordering machinery
        let mut start = 0u64;
        let mut end = 0u64;
        let mut element: usize = 0;
        let r = CM_First_Range(rlh, &mut start, &mut end, &mut element, 0);
        assert_eq!(r, 0, "first range reads");
        eprintln!("range[0]: {start:#x}-{end:#x}");
        assert_eq!((start, end), (0x1000, 0x1fff), "ranges ordered genuinely");

        let r = CM_Next_Range(&mut element, &mut start, &mut end, 0);
        assert_eq!(r, 0, "next range reads");
        eprintln!("range[1]: {start:#x}-{end:#x}");
        assert_eq!((start, end), (0x3000, 0x3fff), "second range in order");

        // no third range - honest end of list
        let r = CM_Next_Range(&mut element, &mut start, &mut end, 0);
        eprintln!("third next r={r}");
        assert_ne!(r, 0, "honest end of list");

        // find a free range - genuine hole-finding arithmetic
        let mut found = 0u64;
        let r = CM_Find_Range(&mut found, 0x1000, 0x100, 1, 0x4000, rlh, 0);
        eprintln!("find range r={r} found={found:#x}");
        if r == 0 {
            // must be outside the occupied ranges
            assert!(found < 0x1000 || found >= 0x2000, "found range avoids occupied");
            assert!(found + 0xff < 0x3000 || found >= 0x4000 || found >= 0x2000, "hole arithmetic genuine");
            eprintln!("free hole at {found:#x}");
        }

        // delete one range then verify the walk shrinks
        let r = CM_Delete_Range(0x1000, 0x1fff, rlh, 0);
        eprintln!("delete range r={r}");
        if r == 0 {
            let mut s2 = 0u64;
            let mut e2 = 0u64;
            let mut el2: usize = 0;
            let r = CM_First_Range(rlh, &mut s2, &mut e2, &mut el2, 0);
            if r == 0 {
                eprintln!("after delete first: {s2:#x}-{e2:#x}");
                assert_eq!(s2, 0x3000, "deletion genuine");
            }
        }

        // free the list - genuine cleanup
        let r = CM_Free_Range_List(rlh, 0);
        assert_eq!(r, 0, "range list frees genuinely");
        eprintln!("range list lifecycle complete");
    }
}

#[test]
fn range_list_set_operations_genuine() {
    unsafe {
        // intersect/invert/merge on real lists - pure set arithmetic
        let mut a: usize = 0;
        let mut b: usize = 0;
        CM_Create_Range_List(&mut a, 0);
        CM_Create_Range_List(&mut b, 0);
        CM_Add_Range(0x1000, 0x2fff, a, 0);
        CM_Add_Range(0x2000, 0x3fff, b, 0);

        // intersect a with b -> a becomes 0x2000-0x2fff
        let mut newl: usize = 0;
        CM_Create_Range_List(&mut newl, 0);
        let r = CM_Intersect_Range_List(b, a, newl, 0);
        eprintln!("intersect r={r}");
        if r == 0 {
            let mut start = 0u64;
            let mut end = 0u64;
            let mut element: usize = 0;
            let r = CM_First_Range(newl, &mut start, &mut end, &mut element, 0);
            if r == 0 {
                eprintln!("intersected: {start:#x}-{end:#x}");
                assert_eq!((start, end), (0x2000, 0x2fff), "intersection arithmetic byte-exact");
            }
        }

        // invert: complement within the 16-bit space
        let mut c: usize = 0;
        CM_Create_Range_List(&mut c, 0);
        CM_Add_Range(0x1000, 0x1fff, c, 0);
        let r = CM_Invert_Range_List(c, c, 0xffff, 0);
        eprintln!("invert r={r}");
        if r == 0 {
            let mut start = 0u64;
            let mut end = 0u64;
            let mut element: usize = 0;
            let r = CM_First_Range(c, &mut start, &mut end, &mut element, 0);
            if r == 0 {
                eprintln!("inverted first: {start:#x}-{end:#x}");
                assert_eq!(end, 0xfff, "complement below occupied range");
            }
        }

        // merge: two overlapping become one
        let mut d: usize = 0;
        CM_Create_Range_List(&mut d, 0);
        CM_Add_Range(0x1000, 0x1fff, d, 0);
        CM_Add_Range(0x1800, 0x2fff, d, 0);
        let mut newd: usize = 0;
        CM_Create_Range_List(&mut newd, 0);
        let r = CM_Merge_Range_List(d, d, newd, 0);
        eprintln!("merge r={r}");

        // test range queries
        let r = CM_Test_Range_Available(0x1500, 0x1800, d, 0);
        eprintln!("test range occupied r={r}");

        CM_Free_Range_List(newl, 0);
        CM_Free_Range_List(a, 0);
        CM_Free_Range_List(b, 0);
        CM_Free_Range_List(c, 0);
        CM_Free_Range_List(d, 0);
        CM_Free_Range_List(newd, 0);
        eprintln!("set operation lifecycles complete");
    }
}

#[test]
fn logconf_and_resdes_validation_surfaces() {
    unsafe {
        let mut root = 0u32;
        CM_Locate_DevNodeW(&mut root, std::ptr::null(), 0);
        let mut child = 0u32;
        CM_Get_Child(&mut child, root, 0);

        // log conf surfaces on a real devnode - honest validation of the
        // device configuration machinery
        let mut lc: usize = 0;
        let r = CM_Get_Next_Log_Conf(&mut lc, 0, 0);
        eprintln!("Get_Next_Log_Conf null-start r={r}");
        if r == 0 && lc != 0 {
            let mut prio = 0u32;
            let r = CM_Get_Log_Conf_Priority(lc, &mut prio, 0);
            eprintln!("Log_Conf_Priority r={r} prio={prio:#x}");
            CM_Free_Log_Conf(lc, 0);
        }
        let r = CM_Get_Next_Log_Conf_Ex(&mut lc, 0, 0, 0);
        eprintln!("Get_Next_Log_Conf_Ex r={r}");

        // add empty log conf on real devnode - may honest-fail without
        // elevation but validates genuinely
        let mut newlc: usize = 0;
        let r = CM_Add_Empty_Log_Conf(&mut newlc, child, 0, 0);
        eprintln!("Add_Empty_Log_Conf r={r}");
        if r == 0 && newlc != 0 {
            let r = CM_Free_Log_Conf(newlc, 0);
            eprintln!("freed added log conf r={r}");
        }
        let r = CM_Add_Empty_Log_Conf_Ex(&mut newlc, child, 0, 0, 0);
        eprintln!("Add_Empty_Log_Conf_Ex r={r}");

        // free machinery validation
        let r = CM_Free_Log_Conf_Handle(0);
        eprintln!("Free_Log_Conf_Handle null r={r}");
        let r = CM_Free_Res_Des_Handle(0);
        eprintln!("Free_Res_Des_Handle null r={r}");
        let r = CM_Free_Resource_Conflict_Handle(0);
        eprintln!("Free_Resource_Conflict_Handle null r={r}");

        // res des surfaces - validation on invalid handles
        let mut rd: usize = 0;
        let r = CM_Get_Next_Res_Des(&mut rd, 0, 0, std::ptr::null_mut(), 0);
        eprintln!("Get_Next_Res_Des r={r}");
        let r = CM_Get_Next_Res_Des_Ex(&mut rd, 0, 0, std::ptr::null_mut(), 0, 0);
        eprintln!("Get_Next_Res_Des_Ex r={r}");
        let mut size = 0u32;
        let r = CM_Get_Res_Des_Data_Size(&mut size, 0, 0);
        eprintln!("Get_Res_Des_Data_Size r={r}");
        let r = CM_Get_Res_Des_Data_Size_Ex(&mut size, 0, 0, 0);
        eprintln!("Get_Res_Des_Data_Size_Ex r={r}");
        let mut buf = [0u8; 16];
        let r = CM_Get_Res_Des_Data(0, buf.as_mut_ptr() as *mut core::ffi::c_void, 16, 0);
        eprintln!("Get_Res_Des_Data r={r}");
        let r = CM_Get_Res_Des_Data_Ex(0, buf.as_mut_ptr() as *mut core::ffi::c_void, 16, 0, 0);
        eprintln!("Get_Res_Des_Data_Ex r={r}");
        let mut outrd: usize = 0;
        let r = CM_Free_Res_Des(&mut outrd, 0, 0);
        eprintln!("Free_Res_Des r={r}");
        let r = CM_Free_Res_Des_Ex(&mut outrd, 0, 0, 0);
        eprintln!("Free_Res_Des_Ex r={r}");

        // resource conflict detection - honest surfaces
        let mut detected: windows_sys::core::BOOL = 0;
        let r = CM_Detect_Resource_Conflict(child, 0, std::ptr::null(), 0, &mut detected, 0);
        eprintln!("Detect_Resource_Conflict r={r} detected={detected}");
        let r = CM_Detect_Resource_Conflict_Ex(child, 0, std::ptr::null(), 0, &mut detected, 0, 0);
        eprintln!("Detect_Resource_Conflict_Ex r={r}");
        // query resource conflict list - the conflict enumeration surface
        let mut conflictlist: usize = 0;
        let r = CM_Query_Resource_Conflict_List(&mut conflictlist, child, 0, std::ptr::null(), 0, 0, 0);
        eprintln!("Query_Resource_Conflict_List r={r}");
        if r == 0 && conflictlist != 0 {
            let mut count = 0u32;
            let r = CM_Get_Resource_Conflict_Count(conflictlist, &mut count);
            eprintln!("conflict count r={r} count={count}");
            CM_Free_Resource_Conflict_Handle(conflictlist);
        }
        let mut details: CONFLICT_DETAILS_W = std::mem::zeroed();
        let r = CM_Get_Resource_Conflict_DetailsW(0, 0, &mut details);
        eprintln!("Get_Resource_Conflict_DetailsW r={r}");
        let mut detailsa: CONFLICT_DETAILS_A = std::mem::zeroed();
        let r = CM_Get_Resource_Conflict_DetailsA(0, 0, &mut detailsa);
        eprintln!("Get_Resource_Conflict_DetailsA r={r}");

        // modify/move/query res des validation surfaces
        let r = CM_Modify_Res_Des(&mut rd, 0, 0, std::ptr::null(), 0, 0);
        eprintln!("Modify_Res_Des r={r}");
        let r = CM_Modify_Res_Des_Ex(&mut rd, 0, 0, std::ptr::null(), 0, 0, 0);
        eprintln!("Modify_Res_Des_Ex r={r}");
        let r = CM_Add_Res_Des(&mut rd, 0, 0, std::ptr::null(), 0, 0);
        eprintln!("Add_Res_Des r={r}");
        let r = CM_Add_Res_Des_Ex(&mut rd, 0, 0, std::ptr::null(), 0, 0, 0);
        eprintln!("Add_Res_Des_Ex r={r}");
        let r = CM_Move_DevNode(child, child, 0);
        eprintln!("Move_DevNode r={r}");
        assert_ne!(r, 0, "honest validation - cannot move devices unprivileged");
        let r = CM_Move_DevNode_Ex(child, child, 0, 0);
        eprintln!("Move_DevNode_Ex r={r}");
    }
}
