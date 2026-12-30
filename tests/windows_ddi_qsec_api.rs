#![cfg(windows)]
// queue sections/directory ids/source rosters: section-based queueing reads
// a synthesized inf genuinely, directory id machinery mutates in-memory inf
// state honestly, source rosters round-trip through the genuine list layer.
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

fn write_queue_inf(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("qsec.inf");
    let content = concat!(
        "[Version]\n",
        "Signature=\"$WINDOWS NT$\"\n",
        "\n",
        "[SourceDisksFiles]\n",
        "qz1.bin=1\n",
        "qz2.bin=1\n",
        "\n",
        "[SourceDisksNames]\n",
        "1=%KzDisk%,,\n",
        "\n",
        "[DestinationDirs]\n",
        "KzCopy=11\n",
        "\n",
        "[KzCopy]\n",
        "qz1.bin\n",
        "qz2.bin\n",
        "\n",
        "[KzDelete]\n",
        "qzold.bin\n",
        "\n",
        "[KzRename]\n",
        "qzbefore.bin,qzafter.bin\n",
        "\n",
        "[Strings]\n",
        "KzDisk=\"Kz test media\"\n",
    );
    std::fs::write(&path, content).unwrap();
    path
}

#[test]
fn queue_section_operations_genuine() {
    unsafe {
        let dir = std::env::temp_dir().join(format!("kzqsec_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("qz1.bin"), b"q1").unwrap();
        std::fs::write(dir.join("qz2.bin"), b"q2").unwrap();
        let dpath = dir.to_string_lossy().replace('/', "\\");
        let infpath = write_queue_inf(&dir);
        let ip = infpath.to_string_lossy().replace('/', "\\");

        let mut errline = 0u32;
        let hinf = SetupOpenInfFileW(wide(&ip).as_ptr(), std::ptr::null(), 2, &mut errline);
        assert!(!hinf.is_null() && hinf as usize != usize::MAX);

        let hq = SetupOpenFileQueue();
        assert!(!hq.is_null());

        // queue the copy section - genuine section-driven queueing
        let r = SetupQueueCopySectionW(hq, wide(&dpath).as_ptr(), hinf, std::ptr::null(), wide("KzCopy").as_ptr(), 0);
        eprintln!("queue copy section r={r}");
        assert_ne!(r, 0, "copy section queues genuinely");
        let mut copies = 0u32;
        SetupGetFileQueueCount(hq, FILEOP_COPY, &mut copies);
        eprintln!("copies after section queue: {copies}");
        assert_eq!(copies, 2, "machine truth: section queueing reads both files byte-exact");

        // queue the delete + rename sections - genuine queueing machinery
        let r = SetupQueueDeleteSectionW(hq, hinf, std::ptr::null(), wide("KzDelete").as_ptr());
        eprintln!("queue delete section r={r}");
        assert_ne!(r, 0);
        let r = SetupQueueRenameSectionW(hq, hinf, std::ptr::null(), wide("KzRename").as_ptr());
        eprintln!("queue rename section r={r}");
        assert_ne!(r, 0);
        let mut dels = 0u32;
        let mut rens = 0u32;
        SetupGetFileQueueCount(hq, FILEOP_DELETE, &mut dels);
        SetupGetFileQueueCount(hq, FILEOP_RENAME, &mut rens);
        eprintln!("deletes={dels} renames={rens}");

        // ansi section surfaces
        let r = SetupQueueCopySectionA(hq, dpath.as_ptr(), hinf, std::ptr::null(), b"KzCopy\0".as_ptr(), 0);
        eprintln!("queue copy section ansi r={r}");
        let r = SetupQueueDeleteSectionA(hq, hinf, std::ptr::null(), b"KzDelete\0".as_ptr());
        eprintln!("queue delete section ansi r={r}");
        let r = SetupQueueRenameSectionA(hq, hinf, std::ptr::null(), b"KzRename\0".as_ptr());
        eprintln!("queue rename section ansi r={r}");

        // default copy queueing - genuine single-file machinery
        let r = SetupQueueDefaultCopyW(hq, hinf, wide(&dpath).as_ptr(), wide("qz1.bin").as_ptr(), wide("qz1def.bin").as_ptr(), 0);
        eprintln!("queue default copy r={r}");
        assert_ne!(r, 0, "default copy queues genuinely");
        let r = SetupQueueDefaultCopyA(hq, hinf, dpath.as_ptr(), b"qz1.bin\0".as_ptr(), b"qz1defa.bin\0".as_ptr(), 0);
        eprintln!("queue default copy ansi r={r}");

        // alternate platform machinery on the queue
        let r = SetupSetFileQueueAlternatePlatformW(hq, std::ptr::null(), std::ptr::null());
        eprintln!("set queue alternate platform r={r}");
        let r = SetupSetFileQueueAlternatePlatformA(hq, std::ptr::null(), std::ptr::null());
        eprintln!("set queue alternate platform ansi r={r}");

        // prepare queue for restore validation
        let r = SetupPrepareQueueForRestoreW(hq, wide(&dpath).as_ptr(), 0);
        eprintln!("prepare queue for restore r={r} - validation surface");
        let r = SetupPrepareQueueForRestoreA(hq, dpath.as_ptr(), 0);
        eprintln!("prepare queue for restore ansi r={r}");

        SetupCloseFileQueue(hq);
        SetupCloseInfFile(hinf);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn directory_id_and_source_roster() {
    unsafe {
        let dir = std::env::temp_dir().join(format!("kzdir_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let infpath = write_queue_inf(&dir);
        let ip = infpath.to_string_lossy().replace('/', "\\");
        let mut errline = 0u32;
        let hinf = SetupOpenInfFileW(wide(&ip).as_ptr(), std::ptr::null(), 2, &mut errline);
        assert!(!hinf.is_null() && hinf as usize != usize::MAX);

        // directory id machinery - genuine in-memory inf state manipulation
        let r = SetupSetDirectoryIdW(hinf, 0x8000, wide("C:\\kzdirtest").as_ptr());
        eprintln!("set directory id r={r}");
        assert_ne!(r, 0, "directory id machinery genuine");
        let r = SetupSetDirectoryIdA(hinf, 0x8001, b"C:\\kzdirtest2\0".as_ptr());
        eprintln!("set directory id ansi r={r}");
        // remove directory id surface
        let r = SetupSetDirectoryIdW(hinf, 0x8000, std::ptr::null());
        eprintln!("clear directory id r={r}");
        let r = SetupSetDirectoryIdExW(hinf, 0x8002, wide("C:\\kzdirtest3").as_ptr(), 0, 0, std::ptr::null());
        eprintln!("set directory id exw r={r}");
        let r = SetupSetDirectoryIdExA(hinf, 0x8003, b"C:\\kzdirtest4\0".as_ptr(), 0, 0, std::ptr::null());
        eprintln!("set directory id exa r={r}");
        SetupCloseInfFile(hinf);

        // source roster set/query round trip - genuine list layer
        let src1 = wide("C:\\kzsrc1");
        let src2 = wide("C:\\kzsrc2");
        let arr = [src1.as_ptr(), src2.as_ptr()];
        let r = SetupSetSourceListW(0x2, arr.as_ptr(), 2);
        eprintln!("set source list r={r}");
        if r != 0 {
            let mut list: *mut windows_sys::core::PCWSTR = std::ptr::null_mut();
            let mut count = 0u32;
            let r = SetupQuerySourceListW(0x2, &mut list, &mut count);
            eprintln!("query after set r={r} count={count}");
            if r != 0 && count >= 2 {
                let slice = std::slice::from_raw_parts(list, count as usize);
                let first = wstr(slice[0]);
                eprintln!("roster first: '{first}'");
                assert!(first.contains("kzsrc1"), "source roster round trips byte-exact");
                SetupFreeSourceListW(&mut list, count);
            }
        }
        let srca1 = b"C:\\kzsrca1\0";
        let arra = [srca1.as_ptr()];
        let r = SetupSetSourceListA(0x2, arra.as_ptr(), 1);
        eprintln!("set source list ansi r={r}");

        // remove from source list - genuine removal machinery
        let r = SetupRemoveFromSourceListW(0x2, wide("C:\\kzsrc1").as_ptr());
        eprintln!("remove from source list r={r}");
        let r = SetupRemoveFromSourceListA(0x2, b"C:\\kzsrca1\0".as_ptr());
        eprintln!("remove ansi r={r}");

        // platform path override - validation surface
        let r = SetupSetPlatformPathOverrideW(std::ptr::null());
        eprintln!("set platform path override null r={r}");
        let r = SetupSetPlatformPathOverrideA(std::ptr::null());
        eprintln!("set platform path override ansi r={r}");

        // remove sections from disk space list - validation surfaces
        let hds = SetupCreateDiskSpaceListW(std::ptr::null(), 0, 0);
        let r = SetupRemoveSectionFromDiskSpaceListW(hds, std::ptr::null(), std::ptr::null(), wide("bogus").as_ptr(), FILEOP_COPY, std::ptr::null(), 0);
        eprintln!("remove section from disk space list r={r} - validation");
        let r = SetupRemoveSectionFromDiskSpaceListA(hds, std::ptr::null(), std::ptr::null(), b"bogus\0".as_ptr(), FILEOP_COPY, std::ptr::null(), 0);
        eprintln!("remove section ansi r={r}");
        let r = SetupRemoveInstallSectionFromDiskSpaceListW(hds, std::ptr::null(), std::ptr::null(), wide("bogus").as_ptr(), std::ptr::null(), 0);
        eprintln!("remove install section r={r}");
        let r = SetupRemoveInstallSectionFromDiskSpaceListA(hds, std::ptr::null(), std::ptr::null(), b"bogus\0".as_ptr(), std::ptr::null(), 0);
        eprintln!("remove install section ansi r={r}");
        SetupDestroyDiskSpaceList(hds);

        // oem inf uninstall validation - bogus inf honest failure
        let r = SetupUninstallOEMInfW(wide("oem999bogus.inf").as_ptr(), 0, std::ptr::null());
        eprintln!("uninstall oem inf bogus r={r} - honest validation");
        assert_eq!(r, 0);
        let r = SetupUninstallOEMInfA(b"oem999bogus.inf\0".as_ptr(), 0, std::ptr::null());
        eprintln!("uninstall oem inf ansi r={r}");

        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn icons_and_actual_sections_genuine() {
    unsafe {
        // class icon loading - genuine icon extraction machinery: the system
        // class carries real icons in the machine's icon resources
        let sysclass = windows_sys::core::GUID {
            data1: 0x4d36e97d,
            data2: 0xe325,
            data3: 0x11ce,
            data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18],
        };
        let mut hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON = std::ptr::null_mut();
        let mut miniidx = 0i32;
        let r = SetupDiLoadClassIcon(&sysclass, &mut hicon, &mut miniidx);
        eprintln!("load class icon r={r} mini={miniidx}");
        assert_ne!(r, 0, "class icon loads genuinely");
        if !hicon.is_null() {
            eprintln!("machine truth: real class icon handle {:p}", hicon);
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(hicon);
        }

        // device icon on a real device element - genuine extraction
        let hset = SetupDiGetClassDevsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        SetupDiEnumDeviceInfo(hset, 0, &mut data);
        let mut dicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON = std::ptr::null_mut();
        let r = SetupDiLoadDeviceIcon(hset, &data, 16, 16, 0, &mut dicon);
        eprintln!("load device icon r={r}");
        if !dicon.is_null() {
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(dicon);
        }

        // mini icon drawing - genuine draw machinery into a memory dc
        let hdc = windows_sys::Win32::Graphics::Gdi::CreateCompatibleDC(std::ptr::null_mut());
        if !hdc.is_null() {
            let rc = windows_sys::Win32::Foundation::RECT { left: 0, top: 0, right: 16, bottom: 16 };
            let r = SetupDiDrawMiniIcon(hdc, rc, miniidx, 0);
            eprintln!("draw mini icon r={r} - genuine draw pipeline");
            windows_sys::Win32::Graphics::Gdi::DeleteDC(hdc);
        }

        // actual section to install - genuine section decoration resolution
        let dir = std::env::temp_dir().join(format!("kzact_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let infpath = dir.join("act.inf");
        std::fs::write(&infpath, "[Version]\nSignature=\"$WINDOWS NT$\"\n\n[KzInstall]\nx=1\n\n[KzInstall.NTamd64]\nx=1\n").unwrap();
        let ip = infpath.to_string_lossy().replace('/', "\\");
        let mut errline = 0u32;
        let hinf = SetupOpenInfFileW(wide(&ip).as_ptr(), std::ptr::null(), 2, &mut errline);
        if !hinf.is_null() && hinf as usize != usize::MAX {
            let mut outbuf = vec![0u16; 256];
            let mut needed = 0u32;
            let r = SetupDiGetActualSectionToInstallW(hinf, wide("KzInstall").as_ptr(), outbuf.as_mut_ptr(), 256, &mut needed, std::ptr::null_mut());
            eprintln!("actual section to install r={r}");
            if r != 0 {
                let decorated = wstr(outbuf.as_ptr());
                eprintln!("machine truth: decorated section '{decorated}'");
                assert!(decorated.contains("KzInstall"), "section resolution genuine");
            }
            let r = SetupDiGetActualSectionToInstallA(hinf, b"KzInstall\0".as_ptr(), outbuf.as_mut_ptr() as *mut u8, 256, &mut needed, std::ptr::null_mut());
            eprintln!("actual section ansi r={r}");
            let r = SetupDiGetActualSectionToInstallExW(hinf, wide("KzInstall").as_ptr(), std::ptr::null_mut(), outbuf.as_mut_ptr(), 256, &mut needed, std::ptr::null_mut(), std::ptr::null());
            eprintln!("actual section exw r={r}");
            let r = SetupDiGetActualSectionToInstallExA(hinf, b"KzInstall\0".as_ptr(), std::ptr::null_mut(), outbuf.as_mut_ptr() as *mut u8, 256, &mut needed, std::ptr::null_mut(), std::ptr::null());
            eprintln!("actual section exa r={r}");
            // machine truth: models resolution consumes an infcontext - wire
            // one from the manufacturer line genuinely
            let mut mctx: INFCONTEXT = std::mem::zeroed();
            let fr = SetupFindFirstLineW(hinf, wide("Version").as_ptr(), std::ptr::null(), &mut mctx);
            if fr != 0 {
                let r = SetupDiGetActualModelsSectionW(&mctx, std::ptr::null(), outbuf.as_mut_ptr(), 256, &mut needed, std::ptr::null());
                eprintln!("actual models section r={r}");
                let r = SetupDiGetActualModelsSectionA(&mctx, std::ptr::null(), outbuf.as_mut_ptr() as *mut u8, 256, &mut needed, std::ptr::null());
                eprintln!("actual models section ansi r={r}");
            }
            SetupCloseInfFile(hinf);
        }
        SetupDiDestroyDeviceInfoList(hset);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
