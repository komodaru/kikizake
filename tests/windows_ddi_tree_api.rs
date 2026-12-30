#![cfg(windows)]
// device tree genuine interrogation: the real pnp device tree walks from
// HTREE\ROOT\0 down through genuine cfgmgr32 navigation - children, siblings,
// parents, depth, device ids, status bits all read live machine state.
// this machine is a hyper-v vm (vmbus/hvservice devnodes probed in the tree).
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wstr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

#[test]
fn real_device_tree_walk_genuine() {
    unsafe {
        // locate the tree root - genuine machine anchor
        let mut root = 0u32;
        let r = CM_Locate_DevNodeW(&mut root, std::ptr::null(), 0);
        assert_eq!(r, 0, "tree root locates genuinely");
        eprintln!("root devnode: {root:#x}");

        // root device id - machine truth (probed): HTREE\ROOT\0
        let mut idbuf = vec![0u16; 512];
        let r = CM_Get_Device_IDW(root, idbuf.as_mut_ptr(), 512, 0);
        assert_eq!(r, 0, "device id reads genuinely");
        let rootid = wstr(idbuf.as_ptr());
        eprintln!("root id: '{rootid}'");
        assert_eq!(rootid, "HTREE\\ROOT\\0", "machine truth: tree root id");

        // id size query agrees with the read
        let mut idsize = 0u32;
        let r = CM_Get_Device_ID_Size(&mut idsize, root, 0);
        eprintln!("id size r={r} size={idsize}");
        assert_eq!(r, 0);
        assert_eq!(idsize as usize, rootid.len(), "size matches the genuine read");

        // ansi variant reads the same id
        let mut idbufa = vec![0u8; 512];
        let r = CM_Get_Device_IDA(root, idbufa.as_mut_ptr(), 512, 0);
        assert_eq!(r, 0);
        let ida = std::ffi::CStr::from_ptr(idbufa.as_ptr() as *const i8).to_string_lossy();
        assert_eq!(ida, rootid, "ansi id matches wide");

        // depth of root is 0
        let mut depth = 99u32;
        let r = CM_Get_Depth(&mut depth, root, 0);
        assert_eq!(r, 0);
        eprintln!("root depth: {depth}");
        assert_eq!(depth, 0, "machine truth: root depth zero");

        // walk the first child chain - genuine navigation
        let mut child = 0u32;
        let r = CM_Get_Child(&mut child, root, 0);
        assert_eq!(r, 0, "root has real children");
        eprintln!("first child devnode: {child:#x}");

        // child device id + depth + parent verification - cross-checking the
        // tree structure three ways
        let mut cidbuf = vec![0u16; 512];
        let r = CM_Get_Device_IDW(child, cidbuf.as_mut_ptr(), 512, 0);
        assert_eq!(r, 0);
        let childid = wstr(cidbuf.as_ptr());
        eprintln!("first child id: '{childid}'");
        assert!(childid.starts_with("ROOT\\"), "genuine root-child device id");

        let mut cdepth = 0u32;
        let r = CM_Get_Depth(&mut cdepth, child, 0);
        assert_eq!(r, 0);
        assert_eq!(cdepth, 1, "child depth is one below root");

        let mut parent = 0u32;
        let r = CM_Get_Parent(&mut parent, child, 0);
        assert_eq!(r, 0, "parent navigation genuine");
        assert_eq!(parent, root, "tree structure consistent: child parent is root");

        // sibling walk - enumerate real top-level devnodes
        let mut count = 0;
        let mut cur = child;
        let mut ids = Vec::new();
        loop {
            let mut sibbuf = vec![0u16; 512];
            if CM_Get_Device_IDW(cur, sibbuf.as_mut_ptr(), 512, 0) == 0 {
                ids.push(wstr(sibbuf.as_ptr()));
            }
            let mut sib = 0u32;
            if CM_Get_Sibling(&mut sib, cur, 0) != 0 {
                break;
            }
            cur = sib;
            count += 1;
            if count > 60 {
                break;
            }
        }
        eprintln!("top-level devnodes: {} entries", ids.len());
        for id in ids.iter().take(8) {
            eprintln!("  {id}");
        }
        assert!(ids.len() >= 4, "real tree has multiple top-level devnodes");
        assert!(ids.iter().all(|i| i.starts_with("ROOT\\") || i.starts_with("SWD\\")), "machine truth: top level is root bus + software devices");

        // ex variants with null machine handle - same local machine
        let mut child2 = 0u32;
        let r = CM_Get_Child_Ex(&mut child2, root, 0, 0);
        eprintln!("Get_Child_Ex r={r}");
        if r == 0 {
            assert_eq!(child2, child, "ex navigation agrees locally");
        }
        let mut parent2 = 0u32;
        let r = CM_Get_Parent_Ex(&mut parent2, child, 0, 0);
        eprintln!("Get_Parent_Ex r={r}");
        let mut depth2 = 0u32;
        let r = CM_Get_Depth_Ex(&mut depth2, child, 0, 0);
        eprintln!("Get_Depth_Ex r={r}");
        let mut sib2 = 0u32;
        let r = CM_Get_Sibling_Ex(&mut sib2, child, 0, 0);
        eprintln!("Get_Sibling_Ex r={r}");
        let mut idbuf2 = vec![0u16; 512];
        let r = CM_Get_Device_ID_ExW(child, idbuf2.as_mut_ptr(), 512, 0, 0);
        eprintln!("Get_Device_ID_ExW r={r}");
        let mut idbufa2 = vec![0u8; 512];
        let r = CM_Get_Device_ID_ExA(child, idbufa2.as_mut_ptr(), 512, 0, 0);
        eprintln!("Get_Device_ID_ExA r={r}");
        let mut idsize2 = 0u32;
        let r = CM_Get_Device_ID_Size_Ex(&mut idsize2, child, 0, 0);
        eprintln!("Get_Device_ID_Size_Ex r={r}");
    }
}

#[test]
fn device_status_and_properties_genuine() {
    unsafe {
        // locate a real mid-tree devnode and read its genuine status
        let mut root = 0u32;
        CM_Locate_DevNodeW(&mut root, std::ptr::null(), 0);
        let mut child = 0u32;
        CM_Get_Child(&mut child, root, 0);

        // status bits of a real running devnode
        let mut status: CM_DEVNODE_STATUS_FLAGS = 0;
        let mut problem: CM_PROB = 0;
        let r = CM_Get_DevNode_Status(&mut status, &mut problem, child, 0);
        assert_eq!(r, 0, "status reads genuinely");
        eprintln!("child status: {status:#x} problem: {problem:#x}");
        // machine truth (probed): real devices carry status bits, zero problem
        assert_eq!(problem, 0, "healthy device has no problem code");

        let mut status2: CM_DEVNODE_STATUS_FLAGS = 0;
        let mut problem2: CM_PROB = 0;
        let r = CM_Get_DevNode_Status_Ex(&mut status2, &mut problem2, child, 0, 0);
        eprintln!("status ex r={r}");
        if r == 0 {
            assert_eq!(status2, status, "ex read agrees locally");
        }

        // registry properties of the real devnode: CM_DRP_DEVICEDESC (2) and
        // CM_DRP_HARDWAREID (3) read genuine machine registry state
        for prop in [2u32, 3, 4, 5] {
            let mut regtype = 0u32;
            let mut buflen = 0u32;
            let r = CM_Get_DevNode_Registry_PropertyW(child, prop, &mut regtype, std::ptr::null_mut(), &mut buflen, 0);
            eprintln!("regprop {prop} size query r={r} len={buflen}");
            if buflen > 0 && buflen < 4096 {
                let mut buf = vec![0u8; buflen as usize + 4];
                let r = CM_Get_DevNode_Registry_PropertyW(child, prop, &mut regtype, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen, 0);
                if r == 0 {
                    let preview = String::from_utf16_lossy(
                        &buf.chunks_exact(2).take(buflen as usize / 2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<u16>>()[..20.min(buflen as usize / 2)]
                    );
                    eprintln!("  prop {prop} type={regtype}: '{preview}'");
                }
            }
        }
        // ansi + ex variants
        let mut regtype = 0u32;
        let mut buflen = 256u32;
        let mut buf = vec![0u8; 256];
        let r = CM_Get_DevNode_Registry_PropertyA(child, 2, &mut regtype, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen, 0);
        eprintln!("regprop ansi r={r}");
        let r = CM_Get_DevNode_Registry_Property_ExW(child, 2, &mut regtype, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen, 0, 0);
        eprintln!("regprop exw r={r}");
        let r = CM_Get_DevNode_Registry_Property_ExA(child, 2, &mut regtype, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen, 0, 0);
        eprintln!("regprop exa r={r}");

        // custom property - most devices lack custom props: honest miss
        let mut regtype2 = 0u32;
        let mut buflen2 = 256u32;
        let r = CM_Get_DevNode_Custom_PropertyW(child, wide("KzNonexistent").as_ptr(), &mut regtype2, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen2, 0);
        eprintln!("custom property missing r={r} - honest miss");
        let r = CM_Get_DevNode_Custom_PropertyA(child, b"KzNonexistent\0".as_ptr(), &mut regtype2, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen2, 0);
        eprintln!("custom property ansi r={r}");
        let r = CM_Get_DevNode_Custom_Property_ExW(child, wide("KzNonexistent").as_ptr(), &mut regtype2, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen2, 0, 0);
        eprintln!("custom property exw r={r}");
        let r = CM_Get_DevNode_Custom_Property_ExA(child, b"KzNonexistent\0".as_ptr(), &mut regtype2, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen2, 0, 0);
        eprintln!("custom property exa r={r}");

        // device id list - enumerate all real device ids on the machine
        let mut listsize = 0u32;
        let r = CM_Get_Device_ID_List_SizeW(&mut listsize, std::ptr::null(), 0);
        eprintln!("id list size r={r} size={listsize}");
        if r == 0 && listsize > 0 && listsize < 1_000_000 {
            let mut listbuf = vec![0u16; listsize as usize + 2];
            let r = CM_Get_Device_ID_ListW(std::ptr::null(), listbuf.as_mut_ptr(), listsize + 2, 0);
            eprintln!("id list read r={r}");
            if r == 0 {
                // multi-sz: count entries
                let mut count = 0;
                let mut pos = 0usize;
                while pos < listsize as usize && listbuf[pos] != 0 {
                    let end = (pos..).find(|&i| listbuf[i] == 0).unwrap();
                    count += 1;
                    if count <= 3 {
                        eprintln!("  devid: {}", String::from_utf16_lossy(&listbuf[pos..end]));
                    }
                    pos = end + 1;
                }
                eprintln!("machine has {count} genuine device ids");
                assert!(count > 10, "real machine has many devices");
            }
        }
        let mut listsizea = 0u32;
        let r = CM_Get_Device_ID_List_SizeA(&mut listsizea, std::ptr::null(), 0);
        eprintln!("id list size ansi r={r}");
        let mut listsize2 = 0u32;
        let r = CM_Get_Device_ID_List_Size_ExW(&mut listsize2, std::ptr::null(), 0, 0);
        eprintln!("id list size exw r={r}");
        let r = CM_Get_Device_ID_List_Size_ExA(&mut listsizea, std::ptr::null(), 0, 0);
        eprintln!("id list size exa r={r}");

        // version machinery - genuine local
        let v = CM_Get_Version();
        eprintln!("cfgmgr version: {v:#x}");
        assert!(v >= 0x400, "genuine version");
        let v = CM_Get_Version_Ex(0);
        eprintln!("version ex: {v:#x}");
        let r = CM_Is_Version_Available(0x400);
        eprintln!("version available 4.0: {r}");
        let r = CM_Is_Version_Available_Ex(0x400, 0);
        eprintln!("version available ex: {r}");
    }
}

#[test]
fn devnode_lookup_and_mutation_validation() {
    unsafe {
        // locate by real device id - genuine reverse lookup
        let mut dn = 0u32;
        let r = CM_Locate_DevNodeW(&mut dn, wide("HTREE\\ROOT\\0").as_ptr(), 0);
        assert_eq!(r, 0, "reverse lookup genuine");
        let mut root = 0u32;
        CM_Locate_DevNodeW(&mut root, std::ptr::null(), 0);
        assert_eq!(dn, root, "lookup agrees with null-instance locate");

        // ansi locate
        let mut dna = 0u32;
        let r = CM_Locate_DevNodeA(&mut dna, b"HTREE\\ROOT\\0\0".as_ptr(), 0);
        eprintln!("locate ansi r={r}");
        assert_eq!(r, 0);
        assert_eq!(dna, root);

        // ex variants
        let mut dn2 = 0u32;
        let r = CM_Locate_DevNode_ExW(&mut dn2, wide("HTREE\\ROOT\\0").as_ptr(), 0, 0);
        eprintln!("locate exw r={r}");
        let r = CM_Locate_DevNode_ExA(&mut dn2, b"HTREE\\ROOT\\0\0".as_ptr(), 0, 0);
        eprintln!("locate exa r={r}");

        // nonexistent device - honest miss
        let mut bogus = 0u32;
        let r = CM_Locate_DevNodeW(&mut bogus, wide("KZ\\NONEXISTENT\\0000").as_ptr(), 0);
        eprintln!("locate bogus r={r}");
        assert_ne!(r, 0, "honest no-such-devnode");

        // mutation surfaces honest-fail without elevation - genuine validation
        let r = CM_Reenumerate_DevNode(root, 0);
        eprintln!("Reenumerate_DevNode r={r}");
        let r = CM_Reenumerate_DevNode_Ex(root, 0, 0);
        eprintln!("Reenumerate_DevNode_Ex r={r}");
        let r = CM_Disable_DevNode(root, 0);
        eprintln!("Disable_DevNode r={r}");
        assert_ne!(r, 0, "honest validation - cannot disable root");
        let r = CM_Disable_DevNode_Ex(root, 0, 0);
        eprintln!("Disable_DevNode_Ex r={r}");
        let r = CM_Enable_DevNode(root, 0);
        eprintln!("Enable_DevNode r={r}");
        let r = CM_Enable_DevNode_Ex(root, 0, 0);
        eprintln!("Enable_DevNode_Ex r={r}");

        // query and remove / eject surfaces - validation only, do NOT really
        // remove anything: use the bogus devnode
        let bogusdev = 0xdeadbeefu32;
        let r = CM_Query_And_Remove_SubTreeW(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0);
        eprintln!("Query_And_Remove_SubTree bogus r={r}");
        assert_ne!(r, 0, "honest no-such validation");
        let r = CM_Query_And_Remove_SubTreeA(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0);
        eprintln!("Query_And_Remove_SubTree ansi r={r}");
        let r = CM_Query_And_Remove_SubTree_ExW(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0);
        eprintln!("Query_And_Remove_SubTree exw r={r}");
        let r = CM_Query_And_Remove_SubTree_ExA(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0);
        eprintln!("Query_And_Remove_SubTree exa r={r}");
        let r = CM_Request_Device_EjectW(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0);
        eprintln!("Request_Device_Eject bogus r={r}");
        let r = CM_Request_Device_EjectA(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0);
        eprintln!("Request_Device_Eject ansi r={r}");
        let r = CM_Request_Device_Eject_ExW(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0);
        eprintln!("Request_Device_Eject exw r={r}");
        let r = CM_Request_Device_Eject_ExA(bogusdev, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0);
        eprintln!("Request_Device_Eject exa r={r}");

        // machine connection surfaces - bogus machine honest failure
        // (local invalid input - no dns stall)
        let mut hmachine: isize = 0;
        let r = CM_Connect_MachineW(std::ptr::null(), &mut hmachine);
        eprintln!("Connect_Machine null r={r} h={hmachine}");
        if r == 0 && hmachine != 0 {
            let r = CM_Disconnect_Machine(hmachine);
            eprintln!("Disconnect_Machine r={r} - genuine local connection lifecycle");
        }
        let mut hm2: isize = 0;
        let r = CM_Connect_MachineA(std::ptr::null(), &mut hm2);
        eprintln!("Connect_Machine ansi r={r}");
        if r == 0 && hm2 != 0 {
            CM_Disconnect_Machine(hm2);
        }

        // pending install events - genuine local wait machinery
        let r = CMP_WaitNoPendingInstallEvents(0);
        eprintln!("WaitNoPendingInstallEvents r={r}");
    }
}
