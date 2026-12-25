#![cfg(windows)]

mod native {
    pub mod gdi;
}

use std::ptr;
use winapi::shared::minwindef::{BOOL, HMETAFILE, LPARAM, LPVOID};
use winapi::shared::windef::{HENHMETAFILE, RECT};
use winapi::um::wingdi as wg;

use native::gdi::{MemoryDc, ansi, temp_file, wide};

fn assert_bool(value: BOOL, name: &str) {
    assert!(value != 0, "{name} failed");
}

unsafe extern "system" fn wmf_record_callback(
    dc: winapi::shared::windef::HDC,
    handles: *mut wg::HANDLETABLE,
    record: *mut wg::METARECORD,
    object_count: i32,
    data: LPARAM,
) -> i32 {
    unsafe {
        let count = &mut *(data as *mut usize);
        *count += 1;
        let played = wg::PlayMetaFileRecord(dc, handles, record, object_count as u32);
        if played == 0 {
            return 0;
        }
    }
    1
}

unsafe extern "system" fn emf_record_callback(
    dc: winapi::shared::windef::HDC,
    handles: *mut wg::HANDLETABLE,
    record: *const wg::ENHMETARECORD,
    object_count: i32,
    data: LPARAM,
) -> i32 {
    unsafe {
        let state = &mut *(data as *mut (usize, bool));
        state.0 += 1;
        if (*record).iType == wg::EMR_GDICOMMENT {
            state.1 = true;
        }
        let played = wg::PlayEnhMetaFileRecord(dc, handles, record, object_count as u32);
        if played == 0 && (*record).iType != wg::EMR_HEADER && (*record).iType != wg::EMR_EOF {
            return 0;
        }
    }
    1
}

fn close_wmf(dc: winapi::shared::windef::HDC, name: &str) -> HMETAFILE {
    let metafile = unsafe { wg::CloseMetaFile(dc) };
    assert!(!metafile.is_null(), "{name}: CloseMetaFile failed");
    metafile
}

fn close_emf(dc: winapi::shared::windef::HDC, name: &str) -> HENHMETAFILE {
    let metafile = unsafe { wg::CloseEnhMetaFile(dc) };
    assert!(!metafile.is_null(), "{name}: CloseEnhMetaFile failed");
    metafile
}

unsafe fn record_wmf_a(path: *const i8) -> HMETAFILE {
    unsafe {
        let dc = wg::CreateMetaFileA(path);
        assert!(!dc.is_null(), "CreateMetaFileA failed");
        assert_bool(wg::Rectangle(dc, 4, 4, 30, 22), "record Rectangle in WMF A");
        close_wmf(dc, "A")
    }
}

unsafe fn record_wmf_w(path: *const u16) -> HMETAFILE {
    unsafe {
        let dc = wg::CreateMetaFileW(path);
        assert!(!dc.is_null(), "CreateMetaFileW failed");
        assert_bool(wg::Rectangle(dc, 5, 5, 32, 24), "record Rectangle in WMF W");
        close_wmf(dc, "W")
    }
}

#[test]
fn gdi_classic_metafiles_bits_copy_playback_and_enumeration_execute() {
    unsafe {
        let Some(memory) = MemoryDc::new(80, 80) else {
            panic!("memory DC failed")
        };
        let output = memory.dc;

        let wmf_a = record_wmf_a(ptr::null());
        let wmf_w = record_wmf_w(ptr::null());
        let copy_a = wg::CopyMetaFileA(wmf_a, ptr::null());
        let copy_w = wg::CopyMetaFileW(wmf_w, ptr::null());
        assert!(!copy_a.is_null() && !copy_w.is_null());

        let bits_size = wg::GetMetaFileBitsEx(wmf_w, 0, ptr::null_mut());
        assert_ne!(bits_size, 0);
        let mut bits = vec![0u8; bits_size as usize];
        assert_eq!(
            wg::GetMetaFileBitsEx(wmf_w, bits_size, bits.as_mut_ptr().cast()),
            bits_size
        );
        let bits_copy = wg::SetMetaFileBitsEx(bits_size, bits.as_ptr());
        assert!(!bits_copy.is_null());

        assert_bool(wg::PlayMetaFile(output, copy_w), "PlayMetaFile");
        let mut enum_count = 0usize;
        assert_bool(
            wg::EnumMetaFile(
                output,
                bits_copy,
                Some(wmf_record_callback),
                (&raw mut enum_count) as LPARAM,
            ),
            "EnumMetaFile",
        );
        assert!(enum_count > 0);

        let disk_a_path = temp_file("classic-a.wmf");
        let disk_w_path = temp_file("classic-w.wmf");
        let disk_a_string = disk_a_path.to_string_lossy().into_owned();
        let disk_w_string = disk_w_path.to_string_lossy().into_owned();
        let disk_a_ansi = ansi(&disk_a_string);
        let disk_w_wide = wide(&disk_w_string);
        let disk_a = record_wmf_a(disk_a_ansi.as_ptr().cast());
        let disk_w = record_wmf_w(disk_w_wide.as_ptr());
        assert_bool(
            wg::DeleteMetaFile(disk_a),
            "DeleteMetaFile disk A recording handle",
        );
        assert_bool(
            wg::DeleteMetaFile(disk_w),
            "DeleteMetaFile disk W recording handle",
        );
        let loaded_a = wg::GetMetaFileA(disk_a_ansi.as_ptr().cast());
        let loaded_w = wg::GetMetaFileW(disk_w_wide.as_ptr());
        println!("GetMetaFileA={loaded_a:?} W={loaded_w:?}");

        let classic_copy_a_path = temp_file("classic-copy-a.wmf");
        let classic_copy_w_path = temp_file("classic-copy-w.wmf");
        let classic_copy_a_ansi = ansi(&classic_copy_a_path.to_string_lossy());
        let classic_copy_w_wide = wide(&classic_copy_w_path.to_string_lossy());
        let copied_disk_a = wg::CopyMetaFileA(wmf_a, classic_copy_a_ansi.as_ptr().cast());
        let copied_disk_w = wg::CopyMetaFileW(wmf_w, classic_copy_w_wide.as_ptr());
        println!("CopyMetaFile to disk A={copied_disk_a:?} W={copied_disk_w:?}");
        if !copied_disk_a.is_null() {
            wg::DeleteMetaFile(copied_disk_a);
        }
        if !copied_disk_w.is_null() {
            wg::DeleteMetaFile(copied_disk_w);
        }
        if !loaded_a.is_null() {
            wg::DeleteMetaFile(loaded_a);
        }
        if !loaded_w.is_null() {
            wg::DeleteMetaFile(loaded_w);
        }

        for handle in [wmf_a, wmf_w, copy_a, copy_w, bits_copy] {
            assert_bool(wg::DeleteMetaFile(handle), "DeleteMetaFile");
        }
        let _ = std::fs::remove_file(disk_a_path);
        let _ = std::fs::remove_file(disk_w_path);
        let _ = std::fs::remove_file(classic_copy_a_path);
        let _ = std::fs::remove_file(classic_copy_w_path);
    }
}

unsafe fn record_emf_w(path: *const u16, frame: *const RECT) -> HENHMETAFILE {
    unsafe {
        let description = wide("kikizake\0gdi enhanced metafile\0");
        let dc = wg::CreateEnhMetaFileW(ptr::null_mut(), path, frame, description.as_ptr());
        assert!(!dc.is_null(), "CreateEnhMetaFileW failed");
        assert_bool(wg::Rectangle(dc, 8, 8, 60, 44), "record Rectangle in EMF W");
        let comment = b"KZKTEST1";
        assert_bool(
            wg::GdiComment(dc, comment.len() as u32, comment.as_ptr()),
            "GdiComment",
        );
        close_emf(dc, "W")
    }
}

unsafe fn record_emf_a(path: *const i8, frame: *const RECT) -> HENHMETAFILE {
    unsafe {
        let description = b"kikizake\0gdi enhanced metafile\0\0";
        let dc = wg::CreateEnhMetaFileA(ptr::null_mut(), path, frame, description.as_ptr().cast());
        assert!(!dc.is_null(), "CreateEnhMetaFileA failed");
        assert_bool(wg::Rectangle(dc, 7, 7, 58, 42), "record Rectangle in EMF A");
        close_emf(dc, "A")
    }
}

#[test]
fn gdi_enhanced_metafiles_records_conversion_and_enumeration_execute() {
    unsafe {
        let Some(memory) = MemoryDc::new(100, 100) else {
            panic!("memory DC failed")
        };
        let output = memory.dc;
        let frame = RECT {
            left: 0,
            top: 0,
            right: 1000,
            bottom: 800,
        };

        let emf_w = record_emf_w(ptr::null(), &raw const frame);
        let emf_a = record_emf_a(ptr::null(), &raw const frame);
        let copy_a = wg::CopyEnhMetaFileA(emf_a, ptr::null());
        let copy_w = wg::CopyEnhMetaFileW(emf_w, ptr::null());
        assert!(!copy_a.is_null() && !copy_w.is_null());

        let mut header: wg::ENHMETAHEADER = std::mem::zeroed();
        assert_ne!(
            wg::GetEnhMetaFileHeader(
                emf_w,
                std::mem::size_of::<wg::ENHMETAHEADER>() as u32,
                &raw mut header
            ),
            0
        );
        assert_eq!(header.iType, wg::EMR_HEADER);
        let description_len_w = wg::GetEnhMetaFileDescriptionW(emf_w, 0, ptr::null_mut());
        assert_ne!(description_len_w, 0);
        let mut description_w = vec![0u16; description_len_w as usize + 2];
        assert_ne!(
            wg::GetEnhMetaFileDescriptionW(
                emf_w,
                description_w.len() as u32,
                description_w.as_mut_ptr()
            ),
            0
        );
        let mut description_a = vec![0i8; 256];
        assert_ne!(
            wg::GetEnhMetaFileDescriptionA(emf_w, 256, description_a.as_mut_ptr()),
            0
        );
        let palette_entries = wg::GetEnhMetaFilePaletteEntries(emf_w, 0, ptr::null_mut());
        println!("GetEnhMetaFilePaletteEntries={palette_entries}");

        let bits_size = wg::GetEnhMetaFileBits(emf_w, 0, ptr::null_mut());
        assert_ne!(bits_size, 0);
        let mut bits = vec![0u8; bits_size as usize];
        assert_eq!(
            wg::GetEnhMetaFileBits(emf_w, bits_size, bits.as_mut_ptr()),
            bits_size
        );
        let bits_copy = wg::SetEnhMetaFileBits(bits_size, bits.as_ptr());
        assert!(!bits_copy.is_null());

        assert_bool(
            wg::PlayEnhMetaFile(output, copy_w, &raw const frame),
            "PlayEnhMetaFile",
        );
        let mut enum_state = (0usize, false);
        assert_bool(
            wg::EnumEnhMetaFile(
                output,
                bits_copy,
                Some(emf_record_callback),
                (&raw mut enum_state) as LPVOID,
                &raw const frame,
            ),
            "EnumEnhMetaFile",
        );
        assert!(enum_state.0 > 0);
        assert!(enum_state.1, "GdiComment record was not enumerated");

        let wmf16_size =
            wg::GetWinMetaFileBits(emf_w, 0, ptr::null_mut(), wg::MM_ANISOTROPIC as i32, output);
        assert_ne!(wmf16_size, 0);
        let mut wmf16 = vec![0u8; wmf16_size as usize];
        assert_eq!(
            wg::GetWinMetaFileBits(
                emf_w,
                wmf16_size,
                wmf16.as_mut_ptr(),
                wg::MM_ANISOTROPIC as i32,
                output
            ),
            wmf16_size,
        );

        let disk_a_path = temp_file("enhanced-a.emf");
        let disk_w_path = temp_file("enhanced-w.emf");
        let disk_a_string = disk_a_path.to_string_lossy().into_owned();
        let disk_w_string = disk_w_path.to_string_lossy().into_owned();
        let disk_a_ansi = ansi(&disk_a_string);
        let disk_w_wide = wide(&disk_w_string);
        let disk_a = record_emf_a(disk_a_ansi.as_ptr().cast(), &raw const frame);
        let disk_w = record_emf_w(disk_w_wide.as_ptr(), &raw const frame);
        assert_bool(
            wg::DeleteEnhMetaFile(disk_a),
            "DeleteEnhMetaFile disk A recording handle",
        );
        assert_bool(
            wg::DeleteEnhMetaFile(disk_w),
            "DeleteEnhMetaFile disk W recording handle",
        );
        let loaded_a = wg::GetEnhMetaFileA(disk_a_ansi.as_ptr().cast());
        let loaded_w = wg::GetEnhMetaFileW(disk_w_wide.as_ptr());
        assert!(!loaded_a.is_null() && !loaded_w.is_null());
        let copy_a_path = temp_file("enhanced-copy-a.emf");
        let copy_w_path = temp_file("enhanced-copy-w.emf");
        let copy_a_ansi = ansi(&copy_a_path.to_string_lossy());
        let copy_w_wide = wide(&copy_w_path.to_string_lossy());
        let copied_disk_a = wg::CopyEnhMetaFileA(emf_a, copy_a_ansi.as_ptr().cast());
        let copied_disk_w = wg::CopyEnhMetaFileW(emf_w, copy_w_wide.as_ptr());
        assert!(!copied_disk_a.is_null() && !copied_disk_w.is_null());

        for handle in [
            loaded_a,
            loaded_w,
            copied_disk_a,
            copied_disk_w,
            emf_w,
            emf_a,
            copy_a,
            copy_w,
            bits_copy,
        ] {
            assert_bool(wg::DeleteEnhMetaFile(handle), "DeleteEnhMetaFile");
        }
        let _ = std::fs::remove_file(disk_a_path);
        let _ = std::fs::remove_file(disk_w_path);
        let _ = std::fs::remove_file(copy_a_path);
        let _ = std::fs::remove_file(copy_w_path);
    }
}
