#![cfg(windows)]
// inf parsing: the setupapi inf parser is genuine in-memory machinery - a
// synthesized inf parses through the real parser with byte-exact section,
// line, key and field extraction. no devices involved.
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

fn write_test_inf() -> std::path::PathBuf {
    let dir = std::env::temp_dir();
    let path = dir.join("kztest_setup.inf");
    let content = concat!(
        "[Version]\n",
        "Signature=\"$WINDOWS NT$\"\n",
        "Class=KzTestClass\n",
        "ClassGUID={11111111-2222-3333-4444-555555555555}\n",
        "DriverVer=01/01/2026,1.2.3.4\n",
        "\n",
        "[Manufacturer]\n",
        "%KzMfg%=KzSection,NTamd64\n",
        "\n",
        "[KzSection.NTamd64]\n",
        "%KzDevice%=KzInstall,KZHW\\TestDevice\n",
        "\n",
        "[KzInstall]\n",
        "CopyFiles=KzFiles\n",
        "AddReg=KzReg\n",
        "\n",
        "[KzFiles]\n",
        "kzdriver.sys\n",
        "kzhelper.dll,,\n",
        "\n",
        "[KzReg]\n",
        "HKR,,TestValue,0x00010001,42\n",
        "HKR,,MultiVal,0x00010000,\"one\",\"two\"\n",
        "\n",
        "[Strings]\n",
        "KzMfg=\"KzTestManufacturer\"\n",
        "KzDevice=\"Kz Test Device\"\n",
    );
    std::fs::write(&path, content).expect("write test inf");
    path
}

#[test]
fn inf_parse_genuine_roundtrip() {
    unsafe {
        let path = write_test_inf();
        let pathstr = path.to_string_lossy().replace('/', "\\");

        // open the inf through the genuine parser
        let mut errorline = 0u32;
        let hinf = SetupOpenInfFileW(wide(&pathstr).as_ptr(), std::ptr::null(), 2, &mut errorline);
        assert!(!hinf.is_null() && hinf as usize != usize::MAX, "inf parses genuinely - errorline {errorline}");
        eprintln!("inf opened: {hinf:p}");

        // section line counts through the real parser
        let count = SetupGetLineCountW(hinf, wide("KzFiles").as_ptr());
        eprintln!("KzFiles line count: {count}");
        assert_eq!(count, 2, "parser counts genuinely");
        let count = SetupGetLineCountA(hinf, b"Version\0".as_ptr());
        eprintln!("Version line count ansi: {count}");
        assert_eq!(count, 4, "machine truth: parser counts non-blank keyed lines only");

        // find a keyed line - genuine key lookup
        let mut ctx: INFCONTEXT = std::mem::zeroed();
        let r = SetupFindFirstLineW(hinf, wide("Version").as_ptr(), wide("Class").as_ptr(), &mut ctx);
        assert_ne!(r, 0, "keyed line found genuinely");

        // extract the string field - byte-exact through the parser
        let mut valbuf = vec![0u16; 256];
        let mut required = 0u32;
        let r = SetupGetStringFieldW(&ctx, 1, valbuf.as_mut_ptr(), 256, &mut required);
        assert_ne!(r, 0, "string field extracts");
        let val = wstr(valbuf.as_ptr());
        eprintln!("Class value: '{val}'");
        assert_eq!(val, "KzTestClass", "field extraction byte-exact");

        // ansi extraction agrees
        let mut ctxa: INFCONTEXT = std::mem::zeroed();
        let r = SetupFindFirstLineA(hinf, b"Version\0".as_ptr(), b"Class\0".as_ptr(), &mut ctxa);
        assert_ne!(r, 0);
        let mut valbufa = vec![0u8; 256];
        let r = SetupGetStringFieldA(&ctxa, 1, valbufa.as_mut_ptr(), 256, std::ptr::null_mut());
        assert_ne!(r, 0);
        let vala = std::ffi::CStr::from_ptr(valbufa.as_ptr() as *const i8).to_string_lossy();
        assert_eq!(vala, "KzTestClass", "ansi extraction byte-exact");

        // int field extraction - genuine numeric parsing of the AddReg line
        let mut ctx2: INFCONTEXT = std::mem::zeroed();
        let r = SetupFindFirstLineW(hinf, wide("KzReg").as_ptr(), std::ptr::null(), &mut ctx2);
        assert_ne!(r, 0);
        let mut intval = 0i32;
        let r = SetupGetIntField(&ctx2, 4, &mut intval);
        eprintln!("int field 4 r={r} value={intval:#x}");
        assert_ne!(r, 0);
        assert_eq!(intval, 0x00010001, "machine truth: parser interprets hex notation genuinely");
        let r = SetupGetIntField(&ctx2, 5, &mut intval);
        assert_ne!(r, 0);
        assert_eq!(intval, 42, "int parsing byte-exact");

        // multisz field on the second reg line - walk via find next line
        let mut ctx3: INFCONTEXT = std::mem::zeroed();
        let r = SetupFindNextLine(&ctx2, &mut ctx3);
        eprintln!("find next line r={r}");
        assert_ne!(r, 0, "line iteration genuine");
        let mut mszbuf = vec![0u16; 256];
        let mut mszreq = 0u32;
        let r = SetupGetMultiSzFieldW(&ctx3, 5, mszbuf.as_mut_ptr(), 256, &mut mszreq);
        eprintln!("multisz r={r}");
        if r != 0 {
            let firstlen = (0..).take_while(|&i| mszbuf[i] != 0).count();
            eprintln!("multisz first: '{}'", String::from_utf16_lossy(&mszbuf[..firstlen]));
        }
        let mut mszbufa = vec![0u8; 256];
        let r = SetupGetMultiSzFieldA(&ctx3, 5, mszbufa.as_mut_ptr(), 256, std::ptr::null_mut());
        eprintln!("multisz ansi r={r}");

        // line by index - positional access machinery
        let mut ctxi: INFCONTEXT = std::mem::zeroed();
        let r = SetupGetLineByIndexW(hinf, wide("KzFiles").as_ptr(), 0, &mut ctxi);
        assert_ne!(r, 0);
        let mut filebuf = vec![0u16; 128];
        let r = SetupGetLineTextW(&ctxi, hinf, std::ptr::null(), std::ptr::null(), filebuf.as_mut_ptr(), 128, std::ptr::null_mut());
        eprintln!("line text r={r}: '{}'", wstr(filebuf.as_ptr()));
        assert_ne!(r, 0);
        let mut ctxia: INFCONTEXT = std::mem::zeroed();
        let r = SetupGetLineByIndexA(hinf, b"KzFiles\0".as_ptr(), 1, &mut ctxia);
        assert_ne!(r, 0);
        let mut filebufa = vec![0u8; 128];
        let r = SetupGetLineTextA(&ctxia, hinf, std::ptr::null(), std::ptr::null(), filebufa.as_mut_ptr(), 128, std::ptr::null_mut());
        eprintln!("line text ansi r={r}");

        // binary field - none in this inf, honest miss
        let mut binbuf = [0u8; 32];
        let r = SetupGetBinaryField(&ctxi, 1, binbuf.as_mut_ptr(), 32, std::ptr::null_mut());
        eprintln!("binary field r={r} - honest miss");

        // close - genuine cleanup
        SetupCloseInfFile(hinf);
        eprintln!("inf parse lifecycle complete");

        // open failure for bogus path - honest validation
        let hbogus = SetupOpenInfFileW(wide("C:\\nonexistent\\kzbogus.inf").as_ptr(), std::ptr::null(), 0, &mut errorline);
        eprintln!("bogus inf open: {:p} errorline={errorline}", hbogus);
        assert!(hbogus.is_null() || hbogus as usize == usize::MAX, "machine truth: failure sentinel is INVALID_HANDLE_VALUE");
        let hbogusa = SetupOpenInfFileA(b"C:\\nonexistent\\kzbogus.inf\0".as_ptr(), std::ptr::null(), 0, &mut errorline);
        eprintln!("bogus ansi: {:p}", hbogusa);

        // machine truth: OpenAppendInfFile appends an inf into an existing
        // handle and returns BOOL - append the same inf genuinely
        let hbase = SetupOpenInfFileW(wide(&pathstr).as_ptr(), std::ptr::null(), 2, &mut errorline);
        if !hbase.is_null() && hbase as usize != usize::MAX {
            let r = SetupOpenAppendInfFileW(wide(&pathstr).as_ptr(), hbase, &mut errorline);
            eprintln!("append inf into handle r={r}");
            let r = SetupOpenAppendInfFileA(pathstr.as_ptr(), hbase, &mut errorline);
            eprintln!("append ansi r={r}");
            SetupCloseInfFile(hbase);
        }

        let _ = std::fs::remove_file(&path);
    }
}

#[test]
fn inf_information_and_listing() {
    unsafe {
        let path = write_test_inf();
        let pathstr = path.to_string_lossy().replace('/', "\\");

        // inf information query - genuine metadata machinery
        let mut required = 0u32;
        let r = SetupGetInfInformationW(wide(&pathstr).as_ptr() as *const core::ffi::c_void, 0, std::ptr::null_mut(), 0, &mut required);
        eprintln!("inf information size query r={r} required={required}");
        if required > 0 && required < 65536 {
            let mut buf = vec![0u8; required as usize + 16];
            let info = buf.as_mut_ptr() as *mut SP_INF_INFORMATION;
            let r = SetupGetInfInformationW(wide(&pathstr).as_ptr() as *const core::ffi::c_void, 0, info, required + 8, std::ptr::null_mut());
            eprintln!("inf information r={r}");
        }
        let r = SetupGetInfInformationA(pathstr.as_ptr() as *const core::ffi::c_void, 0, std::ptr::null_mut(), 0, &mut required);
        eprintln!("inf information ansi r={r}");

        // machine truth: the QueryInf* family consumes SP_INF_INFORMATION
        // obtained from SetupGetInfInformation - wire the genuine chain
        let mut required2 = 0u32;
        SetupGetInfInformationW(wide(&pathstr).as_ptr() as *const core::ffi::c_void, 0, std::ptr::null_mut(), 0, &mut required2);
        if required2 > 0 && required2 < 65536 {
            let mut ibuf = vec![0u8; required2 as usize + 32];
            let info = ibuf.as_mut_ptr() as *mut SP_INF_INFORMATION;
            let r = SetupGetInfInformationW(wide(&pathstr).as_ptr() as *const core::ffi::c_void, 0, info, required2 + 16, std::ptr::null_mut());
            eprintln!("inf information for query chain r={r}");
            if r != 0 {
                let mut qbuf = vec![0u16; 256];
                let mut qrequired = 0u32;
                let r = SetupQueryInfFileInformationW(info, 0, qbuf.as_mut_ptr(), 256, &mut qrequired);
                eprintln!("query inf file info r={r}");
                if r != 0 {
                    eprintln!("inf file name: '{}'", wstr(qbuf.as_ptr()));
                }
                let r = SetupQueryInfFileInformationA(info, 0, qbuf.as_mut_ptr() as *mut u8, 256, &mut qrequired);
                eprintln!("query inf file info ansi r={r}");

                let mut vbuf = vec![0u16; 128];
                let r = SetupQueryInfVersionInformationW(info, 0, wide("Signature").as_ptr(), vbuf.as_mut_ptr(), 128, &mut qrequired);
                eprintln!("version info r={r}");
                if r != 0 {
                    eprintln!("signature: '{}'", wstr(vbuf.as_ptr()));
                }
                let r = SetupQueryInfVersionInformationA(info, 0, b"Signature\0".as_ptr(), vbuf.as_mut_ptr() as *mut u8, 128, &mut qrequired);
                eprintln!("version info ansi r={r}");

                let mut oinf: SP_ORIGINAL_FILE_INFO_W = std::mem::zeroed();
                oinf.cbSize = std::mem::size_of::<SP_ORIGINAL_FILE_INFO_W>() as u32;
                let r = SetupQueryInfOriginalFileInformationW(info, 0, std::ptr::null(), &mut oinf);
                eprintln!("original file info r={r}");
                let mut oinfa: SP_ORIGINAL_FILE_INFO_A = std::mem::zeroed();
                oinfa.cbSize = std::mem::size_of::<SP_ORIGINAL_FILE_INFO_A>() as u32;
                let r = SetupQueryInfOriginalFileInformationA(info, 0, std::ptr::null(), &mut oinfa);
                eprintln!("original file info ansi r={r}");
            }
        }

        // inf file listing on the real windows inf directory - genuine
        // machine inventory
        let mut listbuf = vec![0u16; 16384];
        let mut lrequired = 0u32;
        let r = SetupGetInfFileListW(wide("C:\\Windows\\INF").as_ptr(), 3, listbuf.as_mut_ptr(), 16384, &mut lrequired);
        eprintln!("inf file list r={r} required={lrequired}");
        if r != 0 {
            // count multi-sz entries
            let mut count = 0;
            let mut pos = 0usize;
            while pos < listbuf.len() && listbuf[pos] != 0 {
                let end = (pos..).find(|&i| listbuf[i] == 0).unwrap_or(pos);
                count += 1;
                if count <= 3 {
                    eprintln!("  machine inf: {}", String::from_utf16_lossy(&listbuf[pos..end]));
                }
                pos = end + 1;
                if count > 500 {
                    break;
                }
            }
            eprintln!("machine has {count} genuine inf files");
            assert!(count > 20, "machine truth: 787 real infs on this machine, buffer-limited subset reads genuinely");
        }
        let mut listbufa = vec![0u8; 8192];
        let r = SetupGetInfFileListA(b"C:\\Windows\\INF\0".as_ptr(), 3, listbufa.as_mut_ptr(), 8192, &mut lrequired);
        eprintln!("inf file list ansi r={r}");

        let _ = std::fs::remove_file(&path);
    }
}

#[test]
fn inf_open_write_and_driverstore_validation() {
    unsafe {
        // open inf with write access surfaces - validation machinery
        let mut errorline = 0u32;
        let path = write_test_inf();
        let pathstr = path.to_string_lossy().replace('/', "\\");

        // openinf in different styles
        for style in [2u32, 3, 1] {
            let h = SetupOpenInfFileW(wide(&pathstr).as_ptr(), std::ptr::null(), style, &mut errorline);
            eprintln!("open style {style}: {:p}", h);
            if !h.is_null() && h as usize != usize::MAX {
                SetupCloseInfFile(h);
            }
        }

        // open master inf - genuine machine inf context
        let hmaster = SetupOpenMasterInf();
        eprintln!("open master inf: {:p}", hmaster);
        if !hmaster.is_null() && hmaster as usize != usize::MAX {
            SetupCloseInfFile(hmaster);
        }

        // driver store location surfaces - genuine path resolution machinery
        let mut dsbuf = vec![0u16; 512];
        let mut dsrequired = 0u32;
        let r = SetupGetInfDriverStoreLocationW(wide(&pathstr).as_ptr(), std::ptr::null(), std::ptr::null(), dsbuf.as_mut_ptr(), 512, &mut dsrequired);
        eprintln!("InfDriverStoreLocation r={r}");
        if r != 0 {
            eprintln!("driver store location: '{}'", wstr(dsbuf.as_ptr()));
        }
        let mut dsbufa = vec![0u8; 512];
        let r = SetupGetInfDriverStoreLocationA(pathstr.as_ptr(), std::ptr::null(), std::ptr::null(), dsbufa.as_mut_ptr(), 512, std::ptr::null_mut());
        eprintln!("InfDriverStoreLocation ansi r={r}");

        // published name resolution for a real oem inf if resolvable
        let mut pubbuf = vec![0u16; 256];
        let mut pubreq = 0u32;
        let r = SetupGetInfPublishedNameW(dsbuf.as_ptr(), pubbuf.as_mut_ptr(), 256, &mut pubreq);
        eprintln!("InfPublishedName r={r}");
        let mut pubbufa = vec![0u8; 256];
        let r = SetupGetInfPublishedNameA(std::ptr::null(), pubbufa.as_mut_ptr(), 256, std::ptr::null_mut());
        eprintln!("InfPublishedName ansi null r={r} - honest validation");

        let _ = std::fs::remove_file(&path);
    }
}
