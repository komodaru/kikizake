#![cfg(windows)]

mod native {
    pub mod gdi;
}

use std::ptr;
use winapi::ctypes::c_void;
use winapi::shared::windef::HDC;
use winapi::um::wingdi as wg;
use winapi::um::winnt::HANDLE;

use native::gdi::{MemoryDc, Module, ansi, resolve, temp_file, wide};

type WriteEmbedProc = unsafe extern "C" fn(*mut c_void, *const c_void, u32) -> u32;
type ReadEmbedProc = unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> u32;
type CfpAllocProc = unsafe extern "C" fn(usize) -> *mut c_void;
type CfpReallocProc = unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void;
type CfpFreeProc = unsafe extern "C" fn(*mut c_void);

#[repr(C)]
struct TtEmbedInfo {
    struct_size: u16,
    root_str_size: u16,
    root_str: *mut u16,
}

#[repr(C)]
struct TtLoadInfo {
    struct_size: u16,
    ref_str_size: u16,
    ref_str: *mut u16,
}

#[repr(C)]
struct TtValidationTestParams {
    struct_size: u32,
    test_from_size: i32,
    test_to_size: i32,
    char_set: u32,
    reserved1: u16,
    char_code_count: u16,
    char_code_set: *mut u16,
}

#[repr(C)]
struct TtValidationTestParamsEx {
    struct_size: u32,
    test_from_size: i32,
    test_to_size: i32,
    char_set: u32,
    reserved1: u16,
    char_code_count: u16,
    char_code_set: *mut u32,
}

type TtCharToUnicode = unsafe extern "system" fn(HDC, *mut u8, u32, *mut u16, u32, u32) -> i32;
type TtDeleteEmbeddedFont = unsafe extern "system" fn(HANDLE, u32, *mut u32) -> i32;
type TtEmbedFont = unsafe extern "system" fn(
    HDC,
    u32,
    u32,
    *mut u32,
    *mut u32,
    WriteEmbedProc,
    *mut c_void,
    *mut u16,
    u16,
    u16,
    *mut TtEmbedInfo,
) -> i32;
type TtEmbedFontEx = unsafe extern "system" fn(
    HDC,
    u32,
    u32,
    *mut u32,
    *mut u32,
    WriteEmbedProc,
    *mut c_void,
    *mut u32,
    u16,
    u16,
    *mut TtEmbedInfo,
) -> i32;
type TtEmbedFontFromFileA = unsafe extern "system" fn(
    HDC,
    *const i8,
    u16,
    u32,
    u32,
    *mut u32,
    *mut u32,
    WriteEmbedProc,
    *mut c_void,
    *mut u16,
    u16,
    u16,
    *mut TtEmbedInfo,
) -> i32;
type TtEnableEmbeddingForFacename = unsafe extern "system" fn(*const i8, i32) -> i32;
type TtGetEmbeddedFontInfo = unsafe extern "system" fn(
    u32,
    *mut u32,
    u32,
    *mut u32,
    ReadEmbedProc,
    *mut c_void,
    *mut TtLoadInfo,
) -> i32;
type TtGetEmbeddingType = unsafe extern "system" fn(HDC, *mut u32) -> i32;
type TtGetNewFontName = unsafe extern "system" fn(*mut HANDLE, *mut u16, i32, *mut i8, i32) -> i32;
type TtIsEmbeddingEnabled = unsafe extern "system" fn(HDC, *mut i32) -> i32;
type TtIsEmbeddingEnabledForFacename = unsafe extern "system" fn(*const i8, *mut i32) -> i32;
type TtLoadEmbeddedFont = unsafe extern "system" fn(
    *mut HANDLE,
    u32,
    *mut u32,
    u32,
    *mut u32,
    ReadEmbedProc,
    *mut c_void,
    *mut u16,
    *mut i8,
    *mut TtLoadInfo,
) -> i32;
type TtRunValidationTests = unsafe extern "system" fn(HDC, *mut TtValidationTestParams) -> i32;
type TtRunValidationTestsEx = unsafe extern "system" fn(HDC, *mut TtValidationTestParamsEx) -> i32;
type CreateFontPackageFn = unsafe extern "C" fn(
    *const u8,
    u32,
    *mut *mut u8,
    *mut u32,
    *mut u32,
    u16,
    u16,
    u16,
    u16,
    u16,
    u16,
    *const u16,
    u16,
    CfpAllocProc,
    CfpReallocProc,
    CfpFreeProc,
    *mut c_void,
) -> u32;
type MergeFontPackageFn = unsafe extern "C" fn(
    *const u8,
    u32,
    *const u8,
    u32,
    *mut *mut u8,
    *mut u32,
    *mut u32,
    u16,
    CfpAllocProc,
    CfpReallocProc,
    CfpFreeProc,
    *mut c_void,
) -> u32;

struct EmbedReader<'a> {
    data: &'a [u8],
    offset: usize,
}

unsafe extern "C" fn write_embedded(stream: *mut c_void, buffer: *const c_void, bytes: u32) -> u32 {
    unsafe {
        let output = &mut *(stream as *mut Vec<u8>);
        let input = std::slice::from_raw_parts(buffer.cast::<u8>(), bytes as usize);
        output.extend_from_slice(input);
    }
    bytes
}

unsafe extern "C" fn read_embedded(stream: *mut c_void, buffer: *mut c_void, bytes: u32) -> u32 {
    unsafe {
        let input = &mut *(stream as *mut EmbedReader<'_>);
        let available = input.data.len().saturating_sub(input.offset);
        let count = available.min(bytes as usize);
        std::ptr::copy_nonoverlapping(
            input.data.as_ptr().add(input.offset),
            buffer.cast::<u8>(),
            count,
        );
        input.offset += count;
        count as u32
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetProcessHeap() -> HANDLE;
    fn HeapAlloc(heap: HANDLE, flags: u32, bytes: usize) -> *mut c_void;
    fn HeapReAlloc(heap: HANDLE, flags: u32, memory: *mut c_void, bytes: usize) -> *mut c_void;
    fn HeapFree(heap: HANDLE, flags: u32, memory: *mut c_void) -> i32;
}

unsafe extern "C" fn cfp_alloc(bytes: usize) -> *mut c_void {
    unsafe { HeapAlloc(GetProcessHeap(), 0, bytes) }
}

unsafe extern "C" fn cfp_realloc(memory: *mut c_void, bytes: usize) -> *mut c_void {
    unsafe {
        if memory.is_null() {
            HeapAlloc(GetProcessHeap(), 0, bytes)
        } else {
            HeapReAlloc(GetProcessHeap(), 0, memory, bytes)
        }
    }
}

unsafe extern "C" fn cfp_free(memory: *mut c_void) {
    unsafe {
        if !memory.is_null() {
            HeapFree(GetProcessHeap(), 0, memory);
        }
    }
}

fn selected_arithmetic_font(dc: HDC) -> winapi::shared::windef::HFONT {
    let face = ansi("Arial");
    let font = unsafe {
        wg::CreateFontA(
            20,
            0,
            0,
            0,
            wg::FW_NORMAL as i32,
            0,
            0,
            0,
            wg::DEFAULT_CHARSET as u32,
            wg::OUT_TT_PRECIS as u32,
            wg::CLIP_DEFAULT_PRECIS as u32,
            wg::DEFAULT_QUALITY as u32,
            wg::VARIABLE_PITCH as u32,
            face.as_ptr().cast(),
        )
    };
    assert!(!font.is_null());
    let old = unsafe { wg::SelectObject(dc, font.cast()) };
    assert!(!old.is_null());
    font
}

#[test]
fn gdi_font_resources_memresources_and_scalable_resources_execute() {
    unsafe {
        let source = r"C:\Windows\Fonts\arial.ttf";
        let copied_path = temp_file("resource-font.ttf");
        let copied_string = copied_path.to_string_lossy().into_owned();
        if std::fs::copy(source, &copied_path).is_err() {
            panic!("could not copy Arial font fixture");
        }
        let copied_ansi = ansi(&copied_string);
        let copied_wide = wide(&copied_string);

        let added_a = wg::AddFontResourceA(copied_ansi.as_ptr().cast());
        println!("AddFontResourceA={added_a}");
        assert!(added_a > 0);
        let removed_a = wg::RemoveFontResourceA(copied_ansi.as_ptr().cast());
        println!("RemoveFontResourceA={removed_a}");
        assert_ne!(removed_a, 0);
        let added_w = wg::AddFontResourceW(copied_wide.as_ptr());
        println!("AddFontResourceW={added_w}");
        assert!(added_w > 0);
        let removed_w = wg::RemoveFontResourceW(copied_wide.as_ptr());
        println!("RemoveFontResourceW={removed_w}");
        assert_ne!(removed_w, 0);
        let added_ex_a =
            wg::AddFontResourceExA(copied_ansi.as_ptr().cast(), wg::FR_PRIVATE, ptr::null_mut());
        println!("AddFontResourceExA={added_ex_a}");
        assert!(added_ex_a > 0);
        let removed_ex_a =
            wg::RemoveFontResourceExA(copied_ansi.as_ptr().cast(), wg::FR_PRIVATE, ptr::null_mut());
        println!("RemoveFontResourceExA={removed_ex_a}");
        assert_ne!(removed_ex_a, 0);
        let added_ex_w =
            wg::AddFontResourceExW(copied_wide.as_ptr(), wg::FR_PRIVATE, ptr::null_mut());
        println!("AddFontResourceExW={added_ex_w}");
        assert!(added_ex_w > 0);
        let removed_ex_w =
            wg::RemoveFontResourceExW(copied_wide.as_ptr(), wg::FR_PRIVATE, ptr::null_mut());
        println!("RemoveFontResourceExW={removed_ex_w}");
        assert_ne!(removed_ex_w, 0);

        let mut font_bytes = match std::fs::read(source) {
            Ok(bytes) => bytes,
            Err(error) => panic!("could not read Arial font fixture: {error}"),
        };
        let mut font_count = 0u32;
        let memory_resource = wg::AddFontMemResourceEx(
            font_bytes.as_mut_ptr().cast(),
            font_bytes.len() as u32,
            ptr::null_mut(),
            &raw mut font_count,
        );
        println!("AddFontMemResourceEx={memory_resource:?} count={font_count}");
        assert!(!memory_resource.is_null());
        assert!(font_count > 0);
        let removed_memory = wg::RemoveFontMemResourceEx(memory_resource);
        println!("RemoveFontMemResourceEx={removed_memory}");
        assert_ne!(removed_memory, 0);

        let fot_a_path = temp_file("resource-a.fot");
        let fot_w_path = temp_file("resource-w.fot");
        let fot_a = ansi(&fot_a_path.to_string_lossy());
        let fot_w = wide(&fot_w_path.to_string_lossy());
        let font_file_a = ansi("arial.ttf");
        let font_file_w = wide("arial.ttf");
        let font_dir_a = ansi(r"C:\Windows\Fonts\");
        let font_dir_w = wide(r"C:\Windows\Fonts\");
        let scalable_a = wg::CreateScalableFontResourceA(
            0,
            fot_a.as_ptr().cast(),
            font_file_a.as_ptr().cast(),
            font_dir_a.as_ptr().cast(),
        );
        let scalable_w = wg::CreateScalableFontResourceW(
            0,
            fot_w.as_ptr(),
            font_file_w.as_ptr(),
            font_dir_w.as_ptr(),
        );
        println!("CreateScalableFontResourceA={scalable_a} W={scalable_w}");
        assert_ne!(scalable_a, 0);
        assert_ne!(scalable_w, 0);

        let _ = std::fs::remove_file(copied_path);
        let _ = std::fs::remove_file(fot_a_path);
        let _ = std::fs::remove_file(fot_w_path);
    }
}

#[test]
fn gdi_font_embedding_validation_and_subset_packages_execute() {
    unsafe {
        let Some(memory) = MemoryDc::new(64, 64) else {
            panic!("memory DC failed")
        };
        let dc = memory.dc;
        let font = selected_arithmetic_font(dc);
        let Some(t2embed) = Module::load("t2embed.dll") else {
            panic!("t2embed.dll unavailable")
        };
        let Some(fontsub) = Module::load("fontsub.dll") else {
            panic!("fontsub.dll unavailable")
        };

        let tt_char_to_unicode: TtCharToUnicode = resolve(
            t2embed
                .proc(b"TTCharToUnicode\0")
                .unwrap_or_else(|| panic!("TTCharToUnicode missing")),
        );
        let tt_delete_embedded_font: TtDeleteEmbeddedFont = resolve(
            t2embed
                .proc(b"TTDeleteEmbeddedFont\0")
                .unwrap_or_else(|| panic!("TTDeleteEmbeddedFont missing")),
        );
        let tt_embed_font: TtEmbedFont = resolve(
            t2embed
                .proc(b"TTEmbedFont\0")
                .unwrap_or_else(|| panic!("TTEmbedFont missing")),
        );
        let tt_embed_font_ex: TtEmbedFontEx = resolve(
            t2embed
                .proc(b"TTEmbedFontEx\0")
                .unwrap_or_else(|| panic!("TTEmbedFontEx missing")),
        );
        let tt_embed_font_from_file: TtEmbedFontFromFileA = resolve(
            t2embed
                .proc(b"TTEmbedFontFromFileA\0")
                .unwrap_or_else(|| panic!("TTEmbedFontFromFileA missing")),
        );
        let tt_enable_for_facename: TtEnableEmbeddingForFacename = resolve(
            t2embed
                .proc(b"TTEnableEmbeddingForFacename\0")
                .unwrap_or_else(|| panic!("TTEnableEmbeddingForFacename missing")),
        );
        let tt_get_embedded_font_info: TtGetEmbeddedFontInfo = resolve(
            t2embed
                .proc(b"TTGetEmbeddedFontInfo\0")
                .unwrap_or_else(|| panic!("TTGetEmbeddedFontInfo missing")),
        );
        let tt_get_embedding_type: TtGetEmbeddingType = resolve(
            t2embed
                .proc(b"TTGetEmbeddingType\0")
                .unwrap_or_else(|| panic!("TTGetEmbeddingType missing")),
        );
        let tt_get_new_font_name: TtGetNewFontName = resolve(
            t2embed
                .proc(b"TTGetNewFontName\0")
                .unwrap_or_else(|| panic!("TTGetNewFontName missing")),
        );
        let tt_is_embedding_enabled: TtIsEmbeddingEnabled = resolve(
            t2embed
                .proc(b"TTIsEmbeddingEnabled\0")
                .unwrap_or_else(|| panic!("TTIsEmbeddingEnabled missing")),
        );
        let tt_is_embedding_enabled_for_facename: TtIsEmbeddingEnabledForFacename = resolve(
            t2embed
                .proc(b"TTIsEmbeddingEnabledForFacename\0")
                .unwrap_or_else(|| panic!("TTIsEmbeddingEnabledForFacename missing")),
        );
        let tt_load_embedded_font: TtLoadEmbeddedFont = resolve(
            t2embed
                .proc(b"TTLoadEmbeddedFont\0")
                .unwrap_or_else(|| panic!("TTLoadEmbeddedFont missing")),
        );
        let tt_run_validation_tests: TtRunValidationTests = resolve(
            t2embed
                .proc(b"TTRunValidationTests\0")
                .unwrap_or_else(|| panic!("TTRunValidationTests missing")),
        );
        let tt_run_validation_tests_ex: TtRunValidationTestsEx = resolve(
            t2embed
                .proc(b"TTRunValidationTestsEx\0")
                .unwrap_or_else(|| panic!("TTRunValidationTestsEx missing")),
        );
        let create_font_package: CreateFontPackageFn = resolve(
            fontsub
                .proc(b"CreateFontPackage\0")
                .unwrap_or_else(|| panic!("CreateFontPackage missing")),
        );
        let merge_font_package: MergeFontPackageFn = resolve(
            fontsub
                .proc(b"MergeFontPackage\0")
                .unwrap_or_else(|| panic!("MergeFontPackage missing")),
        );

        let mut char_codes = *b"ABC";
        let mut unicode = [0u16; 3];
        let convert_result =
            tt_char_to_unicode(dc, char_codes.as_mut_ptr(), 3, unicode.as_mut_ptr(), 3, 0);
        println!("TTCharToUnicode={convert_result} unicode={unicode:?}");
        assert_eq!(convert_result, 0);
        assert_eq!(unicode, [65, 66, 67]);

        let mut embedding_privs = 0u32;
        let embedding_type = tt_get_embedding_type(dc, &raw mut embedding_privs);
        let mut enabled = 0;
        let embedding_enabled = tt_is_embedding_enabled(dc, &raw mut enabled);
        let face_name = ansi("Arial");
        let mut enabled_for_face = 0;
        let embedding_enabled_for_face = tt_is_embedding_enabled_for_facename(
            face_name.as_ptr().cast(),
            &raw mut enabled_for_face,
        );
        let bogus_face = ansi(&format!(
            "KikizakeNonexistentEmbeddingProbe{}",
            std::process::id()
        ));
        let enable_for_face = tt_enable_for_facename(bogus_face.as_ptr().cast(), 1);
        println!(
            "TTGetEmbeddingType={embedding_type}/{embedding_privs} enabled={embedding_enabled}/{enabled} face={embedding_enabled_for_face}/{enabled_for_face} enable-nonexistent={enable_for_face}"
        );
        assert_eq!(embedding_type, 0);
        assert_eq!(embedding_enabled, 0);
        assert_eq!(embedding_enabled_for_face, 0);

        let mut subset16 = [65u16, 66, 67];
        let mut embedded: Vec<u8> = Vec::new();
        let mut priv_status = 0u32;
        let mut status = 0u32;
        let embed_result = tt_embed_font(
            dc,
            1,
            1,
            &raw mut priv_status,
            &raw mut status,
            write_embedded,
            (&raw mut embedded).cast(),
            subset16.as_mut_ptr(),
            subset16.len() as u16,
            0,
            ptr::null_mut(),
        );
        println!(
            "TTEmbedFont={embed_result} bytes={} priv={priv_status} status={status}",
            embedded.len()
        );
        assert_eq!(embed_result, 0);
        assert!(!embedded.is_empty());

        let mut subset32 = [65u32, 66, 67];
        let mut embedded_ex: Vec<u8> = Vec::new();
        let mut priv_status_ex = 0u32;
        let mut status_ex = 0u32;
        let embed_ex_result = tt_embed_font_ex(
            dc,
            1,
            1,
            &raw mut priv_status_ex,
            &raw mut status_ex,
            write_embedded,
            (&raw mut embedded_ex).cast(),
            subset32.as_mut_ptr(),
            subset32.len() as u16,
            0,
            ptr::null_mut(),
        );
        println!(
            "TTEmbedFontEx={embed_ex_result} bytes={}",
            embedded_ex.len()
        );
        assert_eq!(embed_ex_result, 0);
        assert!(!embedded_ex.is_empty());

        let font_file = ansi(r"C:\Windows\Fonts\arial.ttf");
        let mut embedded_file: Vec<u8> = Vec::new();
        let embed_file_result = tt_embed_font_from_file(
            dc,
            font_file.as_ptr().cast(),
            0,
            1,
            1,
            &raw mut priv_status,
            &raw mut status,
            write_embedded,
            (&raw mut embedded_file).cast(),
            subset16.as_mut_ptr(),
            subset16.len() as u16,
            0,
            ptr::null_mut(),
        );
        println!(
            "TTEmbedFontFromFileA={embed_file_result} bytes={}",
            embedded_file.len()
        );
        assert_eq!(embed_file_result, 0);
        assert!(!embedded_file.is_empty());

        if embedded.is_empty() {
            embedded = embedded_file.clone();
        }
        let mut reader = EmbedReader {
            data: &embedded,
            offset: 0,
        };
        let mut info_privs = 0u32;
        let mut info_status = 0u32;
        let info_result = tt_get_embedded_font_info(
            0,
            &raw mut info_privs,
            0,
            &raw mut info_status,
            read_embedded,
            (&raw mut reader).cast(),
            ptr::null_mut(),
        );
        println!("TTGetEmbeddedFontInfo={info_result} priv={info_privs} status={info_status}");

        let mut load_reader = EmbedReader {
            data: &embedded,
            offset: 0,
        };
        let mut font_reference: HANDLE = ptr::null_mut();
        let mut load_privs = 0u32;
        let mut load_status = 0u32;
        let load_name = format!("KikizakeEmbeddedArial{}", std::process::id());
        let mut load_win_name = wide(&load_name);
        let mut load_mac_name = ansi(&load_name);
        let load_result = tt_load_embedded_font(
            &raw mut font_reference,
            1,
            &raw mut load_privs,
            0,
            &raw mut load_status,
            read_embedded,
            (&raw mut load_reader).cast(),
            load_win_name.as_mut_ptr(),
            load_mac_name.as_mut_ptr().cast(),
            ptr::null_mut(),
        );
        println!(
            "TTLoadEmbeddedFont={load_result} reference={font_reference:?} priv={load_privs} status={load_status}"
        );
        assert_eq!(load_result, 0);
        assert!(!font_reference.is_null());

        let mut win_name = [0u16; 64];
        let mut mac_name = [0i8; 64];
        let new_name_result = tt_get_new_font_name(
            &raw mut font_reference,
            win_name.as_mut_ptr(),
            64,
            mac_name.as_mut_ptr(),
            64,
        );
        println!("TTGetNewFontName={new_name_result}");
        assert_eq!(new_name_result, 0);
        let mut delete_status = 0u32;
        let delete_result = tt_delete_embedded_font(font_reference, 0, &raw mut delete_status);
        println!("TTDeleteEmbeddedFont={delete_result} status={delete_status}");
        assert_eq!(delete_result, 0);

        let mut validation16 = TtValidationTestParams {
            struct_size: std::mem::size_of::<TtValidationTestParams>() as u32,
            test_from_size: 8,
            test_to_size: 24,
            char_set: 1,
            reserved1: 0,
            char_code_count: subset16.len() as u16,
            char_code_set: subset16.as_mut_ptr(),
        };
        let validation_result = tt_run_validation_tests(dc, &raw mut validation16);
        let mut validation32 = TtValidationTestParamsEx {
            struct_size: std::mem::size_of::<TtValidationTestParamsEx>() as u32,
            test_from_size: 8,
            test_to_size: 24,
            char_set: 1,
            reserved1: 0,
            char_code_count: subset32.len() as u16,
            char_code_set: subset32.as_mut_ptr(),
        };
        let validation_ex_result = tt_run_validation_tests_ex(dc, &raw mut validation32);
        println!("TTRunValidationTests={validation_result} Ex={validation_ex_result}");

        let source = match std::fs::read(r"C:\Windows\Fonts\arial.ttf") {
            Ok(bytes) => bytes,
            Err(error) => panic!("could not read Arial for font package: {error}"),
        };
        let keep_list = [65u16, 66, 67, 97, 98, 99];
        let mut package: *mut u8 = ptr::null_mut();
        let mut package_size = 0u32;
        let mut package_written = 0u32;
        let create_result = create_font_package(
            source.as_ptr(),
            source.len() as u32,
            &raw mut package,
            &raw mut package_size,
            &raw mut package_written,
            1,
            0,
            1,
            0,
            3,
            1,
            keep_list.as_ptr(),
            keep_list.len() as u16,
            cfp_alloc,
            cfp_realloc,
            cfp_free,
            ptr::null_mut(),
        );
        println!("CreateFontPackage={create_result} size={package_size} written={package_written}");
        assert_eq!(create_result, 0);
        assert_ne!(package_written, 0);
        let package_bytes = if create_result == 0 && !package.is_null() {
            Some(std::slice::from_raw_parts(package, package_written as usize).to_vec())
        } else {
            None
        };
        if !package.is_null() {
            cfp_free(package.cast());
        }
        if let Some(package_bytes) = package_bytes {
            let mut merged: *mut u8 = ptr::null_mut();
            let mut merged_size = 0u32;
            let mut merged_written = 0u32;
            let merge_result = merge_font_package(
                ptr::null(),
                0,
                package_bytes.as_ptr(),
                package_bytes.len() as u32,
                &raw mut merged,
                &raw mut merged_size,
                &raw mut merged_written,
                1,
                cfp_alloc,
                cfp_realloc,
                cfp_free,
                ptr::null_mut(),
            );
            println!("MergeFontPackage={merge_result} size={merged_size} written={merged_written}");
            assert_eq!(merge_result, 0);
            assert_ne!(merged_written, 0);
            if !merged.is_null() {
                cfp_free(merged.cast());
            }
        }

        wg::SelectObject(dc, wg::GetStockObject(wg::SYSTEM_FONT as i32));
        wg::DeleteObject(font.cast());
    }
}
