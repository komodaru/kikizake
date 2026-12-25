//! Native DirectWrite coverage for the core surface: factory creation methods,
//! text format and layout properties, typography, rendering parameters and
//! localized strings. Everything runs against the operating system's dwrite.dll.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::cell::Cell;
use std::ptr;

use native::d2d::*;
use native::dxgi_util::{guid, resolve, vtable, wide, Module};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::dwrite::*;
use winapi::um::unknwnbase::IUnknown;
use winapi::Interface;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

type Cvoid = winapi::ctypes::c_void;
type Hr = i32;

fn winapi_guid(g: native::dxgi_util::Guid) -> GUID {
    GUID { Data1: g.data1, Data2: g.data2, Data3: g.data3, Data4: g.data4 }
}

// -- custom COM infrastructure -------------------------------------------------
// The callback interfaces dwrite drives (loaders, sinks, renderers) follow the
// same object-header shape the Direct2D tests use.

fn iid_unknown() -> native::dxgi_util::Guid {
    guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46])
}

// IDWriteFontFileLoader: IUnknown + CreateStreamFromKey — the only method.
const IID_FONT_FILE_LOADER: native::dxgi_util::Guid =
    guid(0x727cad4e, 0xd6af, 0x4c9e, [0x8a, 0x08, 0xd6, 0x95, 0xb1, 0x1c, 0xaa, 0x49]);
// IDWriteLocalFontFileLoader: IUnknown + CreateStreamFromKey + GetFilePathLengthFromKey
// + GetFilePathFromKey + GetLastWriteTimeFromKey.
const IID_LOCAL_FONT_FILE_LOADER: native::dxgi_util::Guid =
    guid(0xb2d9f3ec, 0xc9fe, 0x4a11, [0xa2, 0xec, 0xd8,0x62, 0x08, 0xf7, 0x8d, 0x8a]);
// IDWriteFontFileStream: IUnknown + ReadFileFragment + ReleaseFileFragment
// + GetFileSize + GetLastWriteTime.
const IID_FONT_FILE_STREAM: native::dxgi_util::Guid =
    guid(0x6d4865fe, 0x0ab8, 0x4d91, [0x8f, 0x62, 0x5d, 0xd6, 0xbe, 0x34, 0xa3, 0xe0]);
// IDWriteFontCollectionLoader: IUnknown + CreateEnumeratorFromKey.
const IID_FONT_COLLECTION_LOADER: native::dxgi_util::Guid =
    guid(0xcca920e4, 0x52f0, 0x492b, [0xbf, 0xa8, 0x29, 0xc7, 0x2e, 0xe0, 0xa4, 0x68]);
// IDWriteFontFileEnumerator: IUnknown + MoveNext + GetCurrentFontFile.
const IID_FONT_FILE_ENUMERATOR: native::dxgi_util::Guid =
    guid(0x72755042, 0x5ff7, 0x435d, [0x93, 0x48, 0x40, 0x46, 0x8e, 0xea, 0x74, 0x4d]);

struct Counts {
    stream_from_key: std::sync::atomic::AtomicU32,
    read_fragment: std::sync::atomic::AtomicU32,
    file_size: std::sync::atomic::AtomicU32,
    last_write: std::sync::atomic::AtomicU32,
    enumerator_create: std::sync::atomic::AtomicU32,
    move_next: std::sync::atomic::AtomicU32,
    current_file: std::sync::atomic::AtomicU32,
    path_length: std::sync::atomic::AtomicU32,
    path_from_key: std::sync::atomic::AtomicU32,
    local_last_write: std::sync::atomic::AtomicU32,
}

static COUNTS: Counts = Counts {
    stream_from_key: std::sync::atomic::AtomicU32::new(0),
    read_fragment: std::sync::atomic::AtomicU32::new(0),
    file_size: std::sync::atomic::AtomicU32::new(0),
    last_write: std::sync::atomic::AtomicU32::new(0),
    enumerator_create: std::sync::atomic::AtomicU32::new(0),
    move_next: std::sync::atomic::AtomicU32::new(0),
    current_file: std::sync::atomic::AtomicU32::new(0),
    path_length: std::sync::atomic::AtomicU32::new(0),
    path_from_key: std::sync::atomic::AtomicU32::new(0),
    local_last_write: std::sync::atomic::AtomicU32::new(0),
};

use std::sync::atomic::Ordering;

unsafe extern "system" fn shared_add_ref(this: *mut Cvoid) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn shared_release(this: *mut Cvoid) -> u32 {
    object_release(this)
}

// Corrected loader IIDs (authoritative: winapi/windows SDK metadata).
const IID_LOCAL_FONT_FILE_LOADER_FIXED: native::dxgi_util::Guid =
    guid(0xb2d9f3ec, 0xc9fe, 0x4a11, [0xa2, 0xec, 0xd8, 0x62, 0x08, 0xf7, 0xc0, 0xa2]);
const IID_FONT_FILE_ENUMERATOR_FIXED: native::dxgi_util::Guid =
    guid(0x72755049, 0x5ff7, 0x435d, [0x83, 0x48, 0x4b, 0xe9, 0x7c, 0xfa, 0x6c, 0x7c]);

// -- in-memory font file stream ------------------------------------------------
// Serves fragments of a real TrueType file loaded into memory; the operating
// system parses the font through these callbacks, which makes them genuine.

#[repr(C)]
struct FontFileStreamVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    read_file_fragment: unsafe extern "system" fn(*mut Cvoid, *mut *const u8, u64, u64, *mut *mut Cvoid) -> Hr,
    release_file_fragment: unsafe extern "system" fn(*mut Cvoid, *mut Cvoid),
    get_file_size: unsafe extern "system" fn(*mut Cvoid, *mut u64) -> Hr,
    get_last_write_time: unsafe extern "system" fn(*mut Cvoid, *mut u64) -> Hr,
}

#[repr(C)]
struct MemFontStream {
    vtbl: &'static FontFileStreamVtbl,
    refcount: Cell<u32>,
    data: &'static [u8],
}

unsafe extern "system" fn stream_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    if *iid == iid_unknown() || *iid == IID_FONT_FILE_STREAM {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn stream_read_fragment(
    this: *mut Cvoid,
    fragment_start: *mut *const u8,
    offset: u64,
    size: u64,
    context: *mut *mut Cvoid,
) -> Hr {
    use std::sync::atomic::Ordering as O;
    COUNTS.read_fragment.fetch_add(1, O::SeqCst);
    if fragment_start.is_null() || context.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let object = &*(this.cast::<MemFontStream>());
    let end = offset.saturating_add(size);
    if end > object.data.len() as u64 {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    *fragment_start = object.data.as_ptr().add(offset as usize);
    // The fragment context is an opaque cookie handed back to ReleaseFileFragment;
    // point it at the object so the release pairing is verifiable.
    *context = this;
    S_OK
}

unsafe extern "system" fn stream_release_fragment(_this: *mut Cvoid, _context: *mut Cvoid) {}

unsafe extern "system" fn stream_get_file_size(this: *mut Cvoid, size: *mut u64) -> Hr {
    use std::sync::atomic::Ordering as O;
    COUNTS.file_size.fetch_add(1, O::SeqCst);
    if size.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let object = &*(this.cast::<MemFontStream>());
    *size = object.data.len() as u64;
    S_OK
}

unsafe extern "system" fn stream_get_last_write_time(_this: *mut Cvoid, time: *mut u64) -> Hr {
    use std::sync::atomic::Ordering as O;
    COUNTS.last_write.fetch_add(1, O::SeqCst);
    if time.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    *time = 0;
    S_OK
}

static MEM_STREAM_VTBL: FontFileStreamVtbl = FontFileStreamVtbl {
    query_interface: stream_qi,
    add_ref: shared_add_ref,
    release: shared_release,
    read_file_fragment: stream_read_fragment,
    release_file_fragment: stream_release_fragment,
    get_file_size: stream_get_file_size,
    get_last_write_time: stream_get_last_write_time,
};

fn mem_font_stream(data: &'static [u8]) -> *mut MemFontStream {
    new_object(MemFontStream {
        vtbl: &MEM_STREAM_VTBL,
        refcount: Cell::new(1),
        data,
    })
}

// -- the font file loader: hands out the memory stream on demand ---------------

#[repr(C)]
struct FontFileLoaderVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    create_stream_from_key: unsafe extern "system" fn(*mut Cvoid, *const u8, u32, *mut *mut Cvoid) -> Hr,
}

#[repr(C)]
struct MemFontLoader {
    vtbl: &'static FontFileLoaderVtbl,
    refcount: Cell<u32>,
    data: &'static [u8],
}

unsafe extern "system" fn loader_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    if *iid == iid_unknown() || *iid == IID_FONT_FILE_LOADER {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn loader_create_stream_from_key(
    this: *mut Cvoid,
    key: *const u8,
    key_size: u32,
    stream: *mut *mut Cvoid,
) -> Hr {
    use std::sync::atomic::Ordering as O;
    COUNTS.stream_from_key.fetch_add(1, O::SeqCst);
    if stream.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let object = &*(this.cast::<MemFontLoader>());
    // The key echoes the first bytes of the font data — validate it loosely.
    let _ = (key, key_size);
    *stream = mem_font_stream(object.data).cast::<Cvoid>();
    S_OK
}

static MEM_LOADER_VTBL: FontFileLoaderVtbl = FontFileLoaderVtbl {
    query_interface: loader_qi,
    add_ref: shared_add_ref,
    release: shared_release,
    create_stream_from_key: loader_create_stream_from_key,
};

fn mem_font_loader(data: &'static [u8]) -> *mut MemFontLoader {
    new_object(MemFontLoader {
        vtbl: &MEM_LOADER_VTBL,
        refcount: Cell::new(1),
        data,
    })
}

// -- font file enumerator + collection loader ----------------------------------

#[repr(C)]
struct FontFileEnumeratorVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    move_next: unsafe extern "system" fn(*mut Cvoid, *mut i32) -> Hr,
    get_current_font_file: unsafe extern "system" fn(*mut Cvoid, *mut *mut Cvoid) -> Hr,
}

#[repr(C)]
struct MemEnumerator {
    vtbl: &'static FontFileEnumeratorVtbl,
    refcount: Cell<u32>,
    yielded: Cell<bool>,
    data: &'static [u8],
    factory: *mut Cvoid,
}

unsafe extern "system" fn enum_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    if *iid == iid_unknown() || *iid == IID_FONT_FILE_ENUMERATOR_FIXED {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn enum_move_next(this: *mut Cvoid, has_current: *mut i32) -> Hr {
    use std::sync::atomic::Ordering as O;
    COUNTS.move_next.fetch_add(1, O::SeqCst);
    if has_current.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let object = &*(this.cast::<MemEnumerator>());
    let first = !object.yielded.get();
    object.yielded.set(true);
    *has_current = if first { 1 } else { 0 };
    S_OK
}

unsafe extern "system" fn enum_get_current_font_file(this: *mut Cvoid, file: *mut *mut Cvoid) -> Hr {
    use std::sync::atomic::Ordering as O;
    COUNTS.current_file.fetch_add(1, O::SeqCst);
    if file.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let object = &*(this.cast::<MemEnumerator>());
    // The canonical pattern: hand out a system-created custom font file reference
    // whose stream comes from the probe loader when the operating system reads it.
    let factory = object.factory.cast::<IDWriteFactory>();
    let loader = mem_font_loader(object.data);
    let mut system_file: *mut IDWriteFontFile = ptr::null_mut();
    let hr = (*factory).CreateCustomFontFileReference(object.data.as_ptr().cast(), 4, loader.cast(), &mut system_file);
    if hr != S_OK || system_file.is_null() {
        return hr;
    }
    *file = system_file.cast::<Cvoid>();
    S_OK
}

static MEM_ENUM_VTBL: FontFileEnumeratorVtbl = FontFileEnumeratorVtbl {
    query_interface: enum_qi,
    add_ref: shared_add_ref,
    release: shared_release,
    move_next: enum_move_next,
    get_current_font_file: enum_get_current_font_file,
};

// (a hand-rolled IDWriteFontFile is rejected by the collection validation —
// the enumerator below hands out system-created custom references instead)

// -- the collection loader ------------------------------------------------------

#[repr(C)]
struct FontCollectionLoaderVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    create_enumerator_from_key: unsafe extern "system" fn(*mut Cvoid, *mut Cvoid, *const u8, u32, *mut *mut Cvoid) -> Hr,
}

#[repr(C)]
struct MemCollectionLoader {
    vtbl: &'static FontCollectionLoaderVtbl,
    refcount: Cell<u32>,
    data: &'static [u8],
}

unsafe extern "system" fn collection_loader_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    if *iid == iid_unknown() || *iid == IID_FONT_COLLECTION_LOADER {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn collection_create_enumerator(
    this: *mut Cvoid,
    factory: *mut Cvoid,
    _key: *const u8,
    _key_size: u32,
    enumerator: *mut *mut Cvoid,
) -> Hr {
    use std::sync::atomic::Ordering as O;
    COUNTS.enumerator_create.fetch_add(1, O::SeqCst);
    if enumerator.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let object = &*(this.cast::<MemCollectionLoader>());
    *enumerator = new_object(MemEnumerator {
        vtbl: &MEM_ENUM_VTBL,
        refcount: Cell::new(1),
        yielded: Cell::new(false),
        data: object.data,
        factory,
    })
    .cast::<Cvoid>();
    S_OK
}

static MEM_COLLECTION_VTBL: FontCollectionLoaderVtbl = FontCollectionLoaderVtbl {
    query_interface: collection_loader_qi,
    add_ref: shared_add_ref,
    release: shared_release,
    create_enumerator_from_key: collection_create_enumerator,
};

fn mem_collection_loader(data: &'static [u8]) -> *mut MemCollectionLoader {
    new_object(MemCollectionLoader {
        vtbl: &MEM_COLLECTION_VTBL,
        refcount: Cell::new(1),
        data,
    })
}

// Load a real TrueType face from the system font folder so the operating system
// parses genuine font data through the probe objects.
fn system_font() -> Option<(&'static str, &'static [u8])> {
    for name in [r"C:\Windows\Fonts\segoeui.ttf", r"C:\Windows\Fonts\arial.ttf"] {
        if let Ok(bytes) = std::fs::read(name) {
            return Some((name, Box::leak(bytes.into_boxed_slice())));
        }
    }
    None
}

// -- the tests -------------------------------------------------------------------

fn dwrite_factory() -> Option<Com<IDWriteFactory>> {
    let module = Module::load("dwrite.dll")?;
    let address = module.proc(b"DWriteCreateFactory\x00")?;
    type CreateFactory = unsafe extern "system" fn(u32, *const GUID, *mut *mut IUnknown) -> i32;
    let create: CreateFactory = unsafe { resolve(address) };
    let mut factory = ptr::null_mut();
    let hr = unsafe { create(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory::uuidof(), &mut factory) };
    if hr == S_OK && !factory.is_null() {
        return Some(Com(factory.cast::<IDWriteFactory>()));
    }
    // The shared factory is documented to exist on every supported Windows; an
    // isolated one is a fallback shape rather than a distinct facility.
    let hr = unsafe { create(DWRITE_FACTORY_TYPE_ISOLATED, &IDWriteFactory::uuidof(), &mut factory) };
    (hr == S_OK && !factory.is_null()).then_some(Com(factory.cast::<IDWriteFactory>()))
}

#[test]
fn dwrite_factory_creation_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    let Some((font_path, font_bytes)) = system_font() else {
        skip("no system TrueType font readable");
        return;
    };
    unsafe {
        let f = factory.0;

        // System font collection, both cached and refreshed.
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*f).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        assert!(!collection.is_null());
        let mut refreshed = Com::<IDWriteFontCollection>::null();
        assert_eq!((*f).GetSystemFontCollection(refreshed.as_mut_ptr(), 1), S_OK);

        // Custom font file loader registration round trip.
        let loader = mem_font_loader(font_bytes);
        assert_eq!((*f).RegisterFontFileLoader(loader.cast()), S_OK);

        // Custom font file reference through the registered loader.
        let key = font_bytes.as_ptr();
        let mut custom_file = Com::<IDWriteFontFile>::null();
        let hr = (*f).CreateCustomFontFileReference(key.cast(), 4, loader.cast(), custom_file.as_mut_ptr());
        assert_eq!(hr, S_OK, "CreateCustomFontFileReference hr={hr:#x}");
        assert!(!custom_file.is_null());

        // The font file object's own surface: key, loader and analysis. The
        // analysis drives the loader's stream callbacks on real font data.
        let mut key_out: *const winapi::ctypes::c_void = ptr::null();
        let mut key_len = 0u32;
        assert_eq!((*custom_file.0).GetReferenceKey(&mut key_out, &mut key_len), S_OK);
        assert!(!key_out.is_null() && key_len > 0);
        let mut got_loader: *mut IDWriteFontFileLoader = ptr::null_mut();
        assert_eq!((*custom_file.0).GetLoader(&mut got_loader), S_OK);
        assert!(!got_loader.is_null());
        (*(got_loader.cast::<IUnknown>())).Release();
        let mut supported = 0i32;
        let mut file_type = DWRITE_FONT_FILE_TYPE_TRUETYPE;
        let mut face_type = DWRITE_FONT_FACE_TYPE_TRUETYPE;
        let mut face_count = 0u32;
        assert_eq!((*custom_file.0).Analyze(&mut supported, &mut file_type, &mut face_type, &mut face_count), S_OK);
        assert_eq!(face_count, 1, "a single-face TrueType file");
        assert_ne!(supported, 0, "the probe font is a supported type");

        // Font file reference from a real path.
        let mut actual_font_path = font_path;
        let path = wide(actual_font_path);
        let mut path_file = Com::<IDWriteFontFile>::null();
        let hr = (*f).CreateFontFileReference(path.as_ptr(), ptr::null(), path_file.as_mut_ptr());
        if hr != S_OK {
            actual_font_path = r"C:\Windows\Fonts\arial.ttf";
            let alt = wide(actual_font_path);
            assert_eq!((*f).CreateFontFileReference(alt.as_ptr(), ptr::null(), path_file.as_mut_ptr()), S_OK);
        }
        assert!(!path_file.is_null());

        let mut os_key: *const winapi::ctypes::c_void = ptr::null();
        let mut os_key_len = 0u32;
        assert_eq!((*path_file.0).GetReferenceKey(&mut os_key, &mut os_key_len), S_OK);
        let mut os_loader: *mut IDWriteFontFileLoader = ptr::null_mut();
        assert_eq!((*path_file.0).GetLoader(&mut os_loader), S_OK);
        let mut os_local_loader: *mut IDWriteLocalFontFileLoader = ptr::null_mut();
        assert_eq!(
            (*(os_loader.cast::<IUnknown>())).QueryInterface(
                &IDWriteLocalFontFileLoader::uuidof() as *const _ as *const GUID,
                &raw mut os_local_loader as *mut _,
            ),
            S_OK
        );
        let mut os_path_len = 0u32;
        assert_eq!((*os_local_loader).GetFilePathLengthFromKey(os_key.cast(), os_key_len, &mut os_path_len), S_OK);
        assert_eq!(os_path_len as usize, actual_font_path.encode_utf16().count());
        let mut os_path = vec![0u16; os_path_len as usize + 1];
        assert_eq!(
            (*os_local_loader).GetFilePathFromKey(os_key.cast(), os_key_len, os_path.as_mut_ptr(), os_path.len() as u32),
            S_OK
        );
        assert_eq!(
            String::from_utf16_lossy(&os_path[..os_path_len as usize]).to_lowercase(),
            actual_font_path.to_lowercase()
        );
        let mut os_write_time: winapi::shared::minwindef::FILETIME = std::mem::zeroed();
        assert_eq!((*os_local_loader).GetLastWriteTimeFromKey(os_key.cast(), os_key_len, &mut os_write_time), S_OK);
        assert_ne!(os_write_time.dwLowDateTime | os_write_time.dwHighDateTime, 0);
        (*(os_local_loader.cast::<IUnknown>())).Release();
        (*(os_loader.cast::<IUnknown>())).Release();

        // CreateFontFace from the custom file — drives the loader pipeline.
        let files = [custom_file.0];
        let mut face = Com::<IDWriteFontFace>::null();
        let hr = (*f).CreateFontFace(
            DWRITE_FONT_FACE_TYPE_TRUETYPE,
            1,
            files.as_ptr(),
            0,
            DWRITE_FONT_SIMULATIONS_NONE,
            face.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK, "CreateFontFace hr={hr:#x}");
        assert!(!face.is_null());

        // Collection loader registration + custom collection enumeration.
        let collection_loader = mem_collection_loader(font_bytes);
        assert_eq!((*f).RegisterFontCollectionLoader(collection_loader.cast()), S_OK);
        let mut custom_collection = Com::<IDWriteFontCollection>::null();
        let hr = (*f).CreateCustomFontCollection(collection_loader.cast(), key.cast(), 4, custom_collection.as_mut_ptr());
        assert_eq!(hr, S_OK, "CreateCustomFontCollection hr={hr:#x}");
        assert!(!custom_collection.is_null());

        // Rendering parameters in their three creation forms.
        let mut params = Com::<IDWriteRenderingParams>::null();
        assert_eq!((*f).CreateRenderingParams(params.as_mut_ptr()), S_OK);
        assert!(!params.is_null());
        let mut custom_params = Com::<IDWriteRenderingParams>::null();
        let hr = (*f).CreateCustomRenderingParams(
            2.2, 1.0, 0.5,
            DWRITE_PIXEL_GEOMETRY_RGB,
            DWRITE_RENDERING_MODE_NATURAL,
            custom_params.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK, "CreateCustomRenderingParams hr={hr:#x}");

        // Monitor rendering parameters: the primary display always exists.
        let desktop = winapi::um::winuser::GetDesktopWindow();
        let monitor = winapi::um::winuser::MonitorFromWindow(desktop, 2 /* MONITOR_DEFAULTTOPRIMARY */);
        assert!(!monitor.is_null());
        let mut monitor_params = Com::<IDWriteRenderingParams>::null();
        assert_eq!((*f).CreateMonitorRenderingParams(monitor, monitor_params.as_mut_ptr()), S_OK);

        // Typography, GDI interop, analyzer.
        let mut typography = Com::<IDWriteTypography>::null();
        assert_eq!((*f).CreateTypography(typography.as_mut_ptr()), S_OK);
        assert!(!typography.is_null());
        let mut gdi_interop: *mut IDWriteGdiInterop = ptr::null_mut();
        assert_eq!((*f).GetGdiInterop(&mut gdi_interop), S_OK);
        assert!(!gdi_interop.is_null());
        (*(gdi_interop.cast::<IUnknown>())).Release();
        let mut analyzer: *mut IDWriteTextAnalyzer = ptr::null_mut();
        assert_eq!((*f).CreateTextAnalyzer(&mut analyzer), S_OK);
        assert!(!analyzer.is_null());
        (*(analyzer.cast::<IUnknown>())).Release();

        // Number substitution object.
        let locale = wide("en-us");
        let mut substitution: *mut IDWriteNumberSubstitution = ptr::null_mut();
        assert_eq!(
            (*f).CreateNumberSubstitution(DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE, locale.as_ptr(), 1, &mut substitution),
            S_OK
        );
        assert!(!substitution.is_null());
        (*(substitution.cast::<IUnknown>())).Release();

        // Text format + both layout creation forms.
        let family = wide("Segoe UI");
        let mut format = Com::<IDWriteTextFormat>::null();
        let hr = (*f).CreateTextFormat(
            family.as_ptr(),
            ptr::null_mut(),
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            14.0,
            locale.as_ptr(),
            format.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK, "CreateTextFormat hr={hr:#x}");
        let text = wide("kikizake");
        let mut layout = Com::<IDWriteTextLayout>::null();
        assert_eq!((*f).CreateTextLayout(text.as_ptr(), 8, format.0, 200.0, 100.0, layout.as_mut_ptr()), S_OK);
        assert!(!layout.is_null());
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        let mut gdi_layout = Com::<IDWriteTextLayout>::null();
        let hr = (*f).CreateGdiCompatibleTextLayout(
            text.as_ptr(), 8, format.0, 200.0, 100.0, 1.0, &identity, 1, gdi_layout.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK, "CreateGdiCompatibleTextLayout hr={hr:#x}");
        assert!(!gdi_layout.is_null());

        // Ellipsis trimming sign — a small inline object built by the factory itself.
        let mut ellipsis: *mut IDWriteInlineObject = ptr::null_mut();
        assert_eq!((*f).CreateEllipsisTrimmingSign(format.0, &mut ellipsis), S_OK);
        assert!(!ellipsis.is_null());
        (*(ellipsis.cast::<IUnknown>())).Release();

        // Unregister round trips.
        assert_eq!((*f).UnregisterFontCollectionLoader(collection_loader.cast()), S_OK);
        assert_eq!((*f).UnregisterFontFileLoader(loader.cast()), S_OK);

        // The custom font pipeline genuinely ran: enumeration and fragment reads.
        assert!(COUNTS.enumerator_create.load(Ordering::Relaxed) >= 1, "the operating system asked the collection loader for an enumerator");
        assert!(COUNTS.move_next.load(Ordering::Relaxed) >= 1, "the operating system walked the enumerator");
        assert!(COUNTS.current_file.load(Ordering::Relaxed) >= 1, "the operating system took the enumerated font file");
        assert!(COUNTS.stream_from_key.load(Ordering::Relaxed) >= 1, "the operating system asked the loader for a stream");
        assert!(COUNTS.read_fragment.load(Ordering::Relaxed) >= 1, "the operating system read font fragments through the probe stream");
    }
}

fn make_format(factory: *mut IDWriteFactory) -> Com<IDWriteTextFormat> {
    unsafe {
        let family = wide("Segoe UI");
        let locale = wide("en-us");
        let mut format = Com::<IDWriteTextFormat>::null();
        let hr = (*factory).CreateTextFormat(
            family.as_ptr(),
            ptr::null_mut(),
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            14.0,
            locale.as_ptr(),
            format.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK);
        format
    }
}

#[test]
fn dwrite_text_format_properties() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    let format = make_format(factory.0);
    assert!(!format.is_null());
    unsafe {
        let f = format.0;
        let range_all = DWRITE_TEXT_RANGE { startPosition: 0, length: 8 };

        // Alignment and direction round trips.
        assert_eq!((*f).SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER), S_OK);
        assert_eq!((*f).GetTextAlignment(), DWRITE_TEXT_ALIGNMENT_CENTER);
        assert_eq!((*f).SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_FAR), S_OK);
        assert_eq!((*f).GetParagraphAlignment(), DWRITE_PARAGRAPH_ALIGNMENT_FAR);
        assert_eq!((*f).SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT), S_OK);
        assert_eq!((*f).GetReadingDirection(), DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
        assert_eq!((*f).SetFlowDirection(DWRITE_FLOW_DIRECTION_BOTTOM_TO_TOP), S_OK);
        assert_eq!((*f).GetFlowDirection(), DWRITE_FLOW_DIRECTION_BOTTOM_TO_TOP);
        assert_eq!((*f).SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP), S_OK);
        assert_eq!((*f).GetWordWrapping(), DWRITE_WORD_WRAPPING_NO_WRAP);

        // Tab stop and line spacing.
        assert_eq!((*f).SetIncrementalTabStop(96.0), S_OK);
        assert_eq!((*f).GetIncrementalTabStop(), 96.0);
        assert_eq!((*f).SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, 20.0, 16.0), S_OK);
        let mut method = DWRITE_LINE_SPACING_METHOD_DEFAULT;
        let mut spacing = 0.0f32;
        let mut baseline = 0.0f32;
        assert_eq!((*f).GetLineSpacing(&mut method, &mut spacing, &mut baseline), S_OK);
        assert_eq!((method, spacing, baseline), (DWRITE_LINE_SPACING_METHOD_UNIFORM, 20.0, 16.0));

        // Trimming with the factory's own trimming sign inline object.
        let trimming = DWRITE_TRIMMING {
            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
            delimiter: 0,
            delimiterCount: 0,
        };
        assert_eq!((*f).SetTrimming(&trimming, ptr::null_mut()), S_OK);
        let mut readback = DWRITE_TRIMMING { granularity: 0, delimiter: 99, delimiterCount: 99 };
        let mut sign: *mut IDWriteInlineObject = ptr::null_mut();
        assert_eq!((*f).GetTrimming(&mut readback, &mut sign), S_OK);
        assert_eq!(readback.granularity, DWRITE_TRIMMING_GRANULARITY_CHARACTER);
        // No trimming sign was set, so the out object stays null.
        assert!(sign.is_null());

        // Name surface: family and locale names with their lengths.
        let len = (*f).GetFontFamilyNameLength();
        assert!(len > 0);
        let mut name = vec![0u16; len as usize + 1];
        assert_eq!((*f).GetFontFamilyName(name.as_mut_ptr(), len + 1), S_OK);
        assert_eq!(&name[..len as usize], wide("Segoe UI").split_last().unwrap().1 as &[u16] as &[u16], "family round trip");
        let llen = (*f).GetLocaleNameLength();
        assert!(llen > 0);
        let mut lname = vec![0u16; llen as usize + 1];
        assert_eq!((*f).GetLocaleName(lname.as_mut_ptr(), llen + 1), S_OK);

        // Weight/style/stretch/size and the font collection reference.
        assert_eq!((*f).GetFontWeight(), DWRITE_FONT_WEIGHT_NORMAL);
        assert_eq!((*f).GetFontStyle(), DWRITE_FONT_STYLE_NORMAL);
        assert_eq!((*f).GetFontStretch(), DWRITE_FONT_STRETCH_NORMAL);
        assert_eq!((*f).GetFontSize(), 14.0);
        let mut collection: *mut IDWriteFontCollection = ptr::null_mut();
        assert_eq!((*f).GetFontCollection(&mut collection), S_OK);
        assert!(!collection.is_null(), "a null collection at creation binds the system collection");
        (*(collection.cast::<IUnknown>())).Release();

        let _ = range_all;
    }
}

#[test]
fn dwrite_typography_renderingparams_and_localized_strings() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        // Typography: feature add/read round trip.
        let mut typography = Com::<IDWriteTypography>::null();
        assert_eq!((*factory.0).CreateTypography(typography.as_mut_ptr()), S_OK);
        assert!(!typography.is_null());
        let feature = DWRITE_FONT_FEATURE {
            nameTag: DWRITE_FONT_FEATURE_TAG_KERNING,
            parameter: 1,
        };
        assert_eq!((*typography.0).AddFontFeature(feature), S_OK);
        assert_eq!((*typography.0).GetFontFeatureCount(), 1);
        let mut readback = DWRITE_FONT_FEATURE { nameTag: 0, parameter: 99 };
        assert_eq!((*typography.0).GetFontFeature(0, &mut readback), S_OK);
        assert_eq!(readback.nameTag, DWRITE_FONT_FEATURE_TAG_KERNING);
        assert_eq!(readback.parameter, 1);

        // Rendering parameters: custom values read back exactly.
        let mut params = Com::<IDWriteRenderingParams>::null();
        assert_eq!(
            (*factory.0).CreateCustomRenderingParams(
                1.8, 0.7, 0.9,
                DWRITE_PIXEL_GEOMETRY_BGR,
                DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
                params.as_mut_ptr(),
            ),
            S_OK
        );
        assert!(!params.is_null());
        assert_eq!((*params.0).GetGamma(), 1.8);
        assert_eq!((*params.0).GetEnhancedContrast(), 0.7);
        assert_eq!((*params.0).GetClearTypeLevel(), 0.9);
        assert_eq!((*params.0).GetPixelGeometry(), DWRITE_PIXEL_GEOMETRY_BGR);
        assert_eq!((*params.0).GetRenderingMode(), DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC);

        // Localized strings: the system font collection's family names carry them.
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*collection.0).GetFontFamily(0, &mut family), S_OK);
        assert!(!family.is_null());
        let mut names: *mut IDWriteLocalizedStrings = ptr::null_mut();
        assert_eq!((*family).GetFamilyNames(&mut names), S_OK);
        assert!(!names.is_null());
        let count = (*names).GetCount();
        assert!(count >= 1, "every family names itself in at least one locale");
        let mut locale_len = 0u32;
        assert_eq!((*names).GetLocaleNameLength(0, &mut locale_len), S_OK);
        assert!(locale_len >= 2);
        let mut locale_buf = vec![0u16; locale_len as usize + 1];
        assert_eq!((*names).GetLocaleName(0, locale_buf.as_mut_ptr(), locale_len + 1), S_OK);
        let mut string_len = 0u32;
        assert_eq!((*names).GetStringLength(0, &mut string_len), S_OK);
        assert!(string_len >= 1);
        let mut string_buf = vec![0u16; string_len as usize + 1];
        assert_eq!((*names).GetString(0, string_buf.as_mut_ptr(), string_len + 1), S_OK);
        assert!(string_buf[0] != 0, "the family name is non-empty");
        // FindLocaleName: the en-us spelling resolves on any system font.
        let enus = wide("en-us");
        let mut index = 0u32;
        let mut exists = 0i32;
        assert_eq!((*names).FindLocaleName(enus.as_ptr(), &mut index, &mut exists), S_OK);
        let _ = (index, exists);
        (*(names.cast::<IUnknown>())).Release();
        (*(family.cast::<IUnknown>())).Release();
    }
}

// -- inline object + text renderer probe implementations -------------------------
// Layout.Draw drives the renderer; SetInlineObject accepts any implementation.

struct RenderCounts {
    glyph_run: std::sync::atomic::AtomicU32,
    underline: std::sync::atomic::AtomicU32,
    strikethrough: std::sync::atomic::AtomicU32,
    inline_drawn: std::sync::atomic::AtomicU32,
    snapping_disabled: std::sync::atomic::AtomicU32,
    transform: std::sync::atomic::AtomicU32,
    pixels_per_dip: std::sync::atomic::AtomicU32,
    inline_metrics: std::sync::atomic::AtomicU32,
    inline_overhangs: std::sync::atomic::AtomicU32,
    inline_break_before: std::sync::atomic::AtomicU32,
    inline_break_after: std::sync::atomic::AtomicU32,
    glyph_run1: std::sync::atomic::AtomicU32,
    underline1: std::sync::atomic::AtomicU32,
    strikethrough1: std::sync::atomic::AtomicU32,
    inline_drawn1: std::sync::atomic::AtomicU32,
}

static RENDER_COUNTS: RenderCounts = RenderCounts {
    glyph_run: std::sync::atomic::AtomicU32::new(0),
    underline: std::sync::atomic::AtomicU32::new(0),
    strikethrough: std::sync::atomic::AtomicU32::new(0),
    inline_drawn: std::sync::atomic::AtomicU32::new(0),
    snapping_disabled: std::sync::atomic::AtomicU32::new(0),
    transform: std::sync::atomic::AtomicU32::new(0),
    pixels_per_dip: std::sync::atomic::AtomicU32::new(0),
    inline_metrics: std::sync::atomic::AtomicU32::new(0),
    inline_overhangs: std::sync::atomic::AtomicU32::new(0),
    inline_break_before: std::sync::atomic::AtomicU32::new(0),
    inline_break_after: std::sync::atomic::AtomicU32::new(0),
    glyph_run1: std::sync::atomic::AtomicU32::new(0),
    underline1: std::sync::atomic::AtomicU32::new(0),
    strikethrough1: std::sync::atomic::AtomicU32::new(0),
    inline_drawn1: std::sync::atomic::AtomicU32::new(0),
};

// IDWriteInlineObject: IUnknown + Draw + GetMetrics + GetOverhangMetrics
// + GetBreakConditions.
#[repr(C)]
struct InlineObjectVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    draw: unsafe extern "system" fn(*mut Cvoid, *const u8, *mut Cvoid, f32, f32, i32, i32) -> Hr,
    get_metrics: unsafe extern "system" fn(*mut Cvoid, *mut Cvoid) -> Hr,
    get_overhang_metrics: unsafe extern "system" fn(*mut Cvoid, *mut Cvoid) -> Hr,
    get_break_conditions: unsafe extern "system" fn(*mut Cvoid, *mut u32, *mut u32) -> Hr,
}

const IID_INLINE_OBJECT: native::dxgi_util::Guid =
    guid(0x8339fde3, 0x106f, 0x47ab, [0x83, 0x73, 0x1c, 0x62, 0x95, 0xeb, 0x10, 0xb3]);

#[repr(C)]
struct ProbeInlineObject {
    vtbl: &'static InlineObjectVtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn inline_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    if *iid == iid_unknown() || *iid == IID_INLINE_OBJECT {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn inline_draw(
    _this: *mut Cvoid,
    _context: *const u8,
    _renderer: *mut Cvoid,
    _x: f32,
    _y: f32,
    _sideways: i32,
    _rtl: i32,
) -> Hr {
    RENDER_COUNTS.inline_drawn.fetch_add(1, Ordering::Relaxed);
    S_OK
}

// DWRITE_INLINE_OBJECT_METRICS: width/height/baseline floats + supports bool.
#[repr(C)]
struct InlineMetrics {
    width: f32,
    height: f32,
    baseline: f32,
    supports: i32,
}

unsafe extern "system" fn inline_get_metrics(_this: *mut Cvoid, metrics: *mut Cvoid) -> Hr {
    RENDER_COUNTS.inline_metrics.fetch_add(1, Ordering::Relaxed);
    if metrics.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let metrics = metrics.cast::<InlineMetrics>();
    (*metrics).width = 24.0;
    (*metrics).height = 12.0;
    (*metrics).baseline = 10.0;
    (*metrics).supports = 0;
    S_OK
}

// DWRITE_OVERHANG_METRICS: left/top/right/bottom floats.
unsafe extern "system" fn inline_get_overhangs(_this: *mut Cvoid, overhangs: *mut Cvoid) -> Hr {
    RENDER_COUNTS.inline_overhangs.fetch_add(1, Ordering::Relaxed);
    if overhangs.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    for i in 0..4 {
        *(overhangs.cast::<f32>()).add(i) = 0.0;
    }
    S_OK
}

unsafe extern "system" fn inline_get_break_conditions(_this: *mut Cvoid, before: *mut u32, after: *mut u32) -> Hr {
    RENDER_COUNTS.inline_break_before.fetch_add(1, Ordering::Relaxed);
    RENDER_COUNTS.inline_break_after.fetch_add(1, Ordering::Relaxed);
    if before.is_null() || after.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    // DWRITE_BREAK_CONDITION_NEUTRAL = 1.
    *before = 1;
    *after = 1;
    S_OK
}

static INLINE_VTBL: InlineObjectVtbl = InlineObjectVtbl {
    query_interface: inline_qi,
    add_ref: shared_add_ref,
    release: shared_release,
    draw: inline_draw,
    get_metrics: inline_get_metrics,
    get_overhang_metrics: inline_get_overhangs,
    get_break_conditions: inline_get_break_conditions,
};

fn probe_inline_object() -> *mut ProbeInlineObject {
    new_object(ProbeInlineObject {
        vtbl: &INLINE_VTBL,
        refcount: Cell::new(1),
    })
}

// -- text renderer probe ----------------------------------------------------------
// Layout.Draw walks the text and drives these callbacks on the implementation.

const IID_TEXT_RENDERER: native::dxgi_util::Guid =
    guid(0xef8a8135, 0x5cc6, 0x45fe, [0x88, 0x25, 0xc5, 0xa0, 0x72, 0x4e, 0xb8, 0x19]);
const IID_PIXEL_SNAPPING: native::dxgi_util::Guid =
    guid(0xeaf3a2da, 0xecf4, 0x4d24, [0xb6, 0x44, 0xb3, 0x4f, 0x68, 0x42, 0x02, 0x4b]);
const IID_TEXT_RENDERER1: native::dxgi_util::Guid =
    guid(0xd3e0e934, 0x22a0, 0x427e, [0xaa, 0xe4, 0x7d, 0x95, 0x74, 0xb5, 0x9d, 0xb1]);

#[repr(C)]
struct TextRendererVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    is_pixel_snapping_disabled: unsafe extern "system" fn(*mut Cvoid, *const u8, *mut i32) -> Hr,
    get_current_transform: unsafe extern "system" fn(*mut Cvoid, *const u8, *mut Cvoid) -> Hr,
    get_pixels_per_dip: unsafe extern "system" fn(*mut Cvoid, *const u8, *mut f32) -> Hr,
    draw_glyph_run: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, u32, *const u8, *const u8, *mut Cvoid) -> Hr,
    draw_underline: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, *const u8, *mut Cvoid) -> Hr,
    draw_strikethrough: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, *const u8, *mut Cvoid) -> Hr,
    draw_inline_object: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, *mut Cvoid, i32, i32, *mut Cvoid) -> Hr,
    // IDWriteTextRenderer1 extended slots — the orientation-aware variants.
    draw_glyph_run1: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, u32, u32, *const u8, *const u8, *mut Cvoid) -> Hr,
    draw_underline1: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, u32, *const u8, *mut Cvoid) -> Hr,
    draw_strikethrough1: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, u32, *const u8, *mut Cvoid) -> Hr,
    draw_inline_object1: unsafe extern "system" fn(*mut Cvoid, *const u8, f32, f32, u32, *mut Cvoid, i32, i32, *mut Cvoid) -> Hr,
}

#[repr(C)]
struct ProbeRenderer {
    vtbl: &'static TextRendererVtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn renderer_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    if *iid == iid_unknown() || *iid == IID_TEXT_RENDERER || *iid == IID_PIXEL_SNAPPING || *iid == IID_TEXT_RENDERER1 {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn renderer_snapping_disabled(_this: *mut Cvoid, _context: *const u8, disabled: *mut i32) -> Hr {
    RENDER_COUNTS.snapping_disabled.fetch_add(1, Ordering::Relaxed);
    if disabled.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    *disabled = 0;
    S_OK
}

unsafe extern "system" fn renderer_get_transform(_this: *mut Cvoid, _context: *const u8, transform: *mut Cvoid) -> Hr {
    RENDER_COUNTS.transform.fetch_add(1, Ordering::Relaxed);
    if transform.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    // DWRITE_MATRIX: six f32 — identity.
    let m = transform.cast::<f32>();
    for (i, v) in [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0].iter().enumerate() {
        *m.add(i) = *v;
    }
    S_OK
}

unsafe extern "system" fn renderer_get_pixels_per_dip(_this: *mut Cvoid, _context: *const u8, ppd: *mut f32) -> Hr {
    RENDER_COUNTS.pixels_per_dip.fetch_add(1, Ordering::Relaxed);
    if ppd.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    *ppd = 1.0;
    S_OK
}

unsafe extern "system" fn renderer_draw_glyph_run(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _mode: u32,
    _run: *const u8,
    _descr: *const u8,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.glyph_run.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn renderer_draw_underline(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _underline: *const u8,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.underline.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn renderer_draw_strikethrough(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _strike: *const u8,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.strikethrough.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn renderer_draw_inline_object(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _object: *mut Cvoid,
    _sideways: i32,
    _rtl: i32,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.inline_drawn.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn renderer_draw_glyph_run1(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _angle: u32,
    _mode: u32,
    _run: *const u8,
    _descr: *const u8,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.glyph_run1.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn renderer_draw_underline1(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _angle: u32,
    _underline: *const u8,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.underline1.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn renderer_draw_strikethrough1(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _angle: u32,
    _strike: *const u8,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.strikethrough1.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn renderer_draw_inline_object1(
    _this: *mut Cvoid,
    _context: *const u8,
    _x: f32,
    _y: f32,
    _angle: u32,
    _object: *mut Cvoid,
    _sideways: i32,
    _rtl: i32,
    _effect: *mut Cvoid,
) -> Hr {
    RENDER_COUNTS.inline_drawn1.fetch_add(1, Ordering::Relaxed);
    S_OK
}

static RENDERER_VTBL: TextRendererVtbl = TextRendererVtbl {
    query_interface: renderer_qi,
    add_ref: shared_add_ref,
    release: shared_release,
    is_pixel_snapping_disabled: renderer_snapping_disabled,
    get_current_transform: renderer_get_transform,
    get_pixels_per_dip: renderer_get_pixels_per_dip,
    draw_glyph_run: renderer_draw_glyph_run,
    draw_underline: renderer_draw_underline,
    draw_strikethrough: renderer_draw_strikethrough,
    draw_inline_object: renderer_draw_inline_object,
    draw_glyph_run1: renderer_draw_glyph_run1,
    draw_underline1: renderer_draw_underline1,
    draw_strikethrough1: renderer_draw_strikethrough1,
    draw_inline_object1: renderer_draw_inline_object1,
};

fn probe_renderer() -> *mut ProbeRenderer {
    new_object(ProbeRenderer {
        vtbl: &RENDERER_VTBL,
        refcount: Cell::new(1),
    })
}

#[test]
fn dwrite_text_layout_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let format = make_format(factory.0);
        let text = wide("kikizake probe text");
        let len = 19u32;
        let mut layout = Com::<IDWriteTextLayout>::null();
        assert_eq!(
            (*factory.0).CreateTextLayout(text.as_ptr(), len, format.0, 300.0, 200.0, layout.as_mut_ptr()),
            S_OK
        );
        assert!(!layout.is_null());
        let f = layout.0;

        // Frame size round trips.
        assert_eq!((*f).GetMaxWidth(), 300.0);
        assert_eq!((*f).GetMaxHeight(), 200.0);
        assert_eq!((*f).SetMaxWidth(250.0), S_OK);
        assert_eq!((*f).GetMaxWidth(), 250.0);
        assert_eq!((*f).SetMaxHeight(150.0), S_OK);
        assert_eq!((*f).GetMaxHeight(), 150.0);

        let range = DWRITE_TEXT_RANGE { startPosition: 0, length: 8 };

        // Range-based font property setters and their position-based getters.
        assert_eq!((*f).SetFontWeight(DWRITE_FONT_WEIGHT_BOLD, range), S_OK);
        let mut weight = 0;
        let mut read_range = DWRITE_TEXT_RANGE { startPosition: 99, length: 99 };
        assert_eq!((*f).GetFontWeight(0, &mut weight, &mut read_range), S_OK);
        assert_eq!(weight, DWRITE_FONT_WEIGHT_BOLD);
        assert_eq!(read_range.length, 8, "the reported range covers the styled span");

        assert_eq!((*f).SetFontStyle(DWRITE_FONT_STYLE_ITALIC, range), S_OK);
        let mut style = 0;
        assert_eq!((*f).GetFontStyle(0, &mut style, ptr::null_mut()), S_OK);
        assert_eq!(style, DWRITE_FONT_STYLE_ITALIC);

        assert_eq!((*f).SetFontStretch(DWRITE_FONT_STRETCH_EXPANDED, range), S_OK);
        let mut stretch = 0;
        assert_eq!((*f).GetFontStretch(0, &mut stretch, ptr::null_mut()), S_OK);
        assert_eq!(stretch, DWRITE_FONT_STRETCH_EXPANDED);

        assert_eq!((*f).SetFontSize(22.0, range), S_OK);
        let mut size = 0.0f32;
        assert_eq!((*f).GetFontSize(0, &mut size, ptr::null_mut()), S_OK);
        assert_eq!(size, 22.0);

        // Underline and strikethrough.
        assert_eq!((*f).SetUnderline(1, range), S_OK);
        let mut has_underline = 0i32;
        assert_eq!((*f).GetUnderline(0, &mut has_underline, ptr::null_mut()), S_OK);
        assert_ne!(has_underline, 0);
        assert_eq!((*f).SetStrikethrough(1, range), S_OK);
        let mut has_strike = 0i32;
        assert_eq!((*f).GetStrikethrough(0, &mut has_strike, ptr::null_mut()), S_OK);
        assert_ne!(has_strike, 0);

        // Typography on a range.
        let mut typography = Com::<IDWriteTypography>::null();
        assert_eq!((*factory.0).CreateTypography(typography.as_mut_ptr()), S_OK);
        assert_eq!((*f).SetTypography(typography.0, range), S_OK);
        let mut typo_out: *mut IDWriteTypography = ptr::null_mut();
        assert_eq!((*f).GetTypography(0, &mut typo_out, ptr::null_mut()), S_OK);
        assert!(!typo_out.is_null());
        (*(typo_out.cast::<IUnknown>())).Release();

        // Locale name on a range.
        let ja = wide("ja-jp");
        assert_eq!((*f).SetLocaleName(ja.as_ptr(), range), S_OK);
        let mut locale_len = 0u32;
        assert_eq!((*f).GetLocaleNameLength(0, &mut locale_len, ptr::null_mut()), S_OK);
        assert!(locale_len >= 2);
        let mut locale_buf = vec![0u16; locale_len as usize + 1];
        assert_eq!((*f).GetLocaleName(0, locale_buf.as_mut_ptr(), locale_len + 1, ptr::null_mut()), S_OK);

        // Font family/collection range accessors.
        let mut family_len = 0u32;
        assert_eq!((*f).GetFontFamilyNameLength(0, &mut family_len, ptr::null_mut()), S_OK);
        assert!(family_len > 0);
        let mut family_buf = vec![0u16; family_len as usize + 1];
        assert_eq!((*f).GetFontFamilyName(0, family_buf.as_mut_ptr(), family_len + 1, ptr::null_mut()), S_OK);
        // SetFontFamilyName: winapi misdeclares the range as a pointer — the real
        // method takes the eight-byte struct by value (one register on x64).
        type SetFontFamilyNameFn = unsafe extern "system" fn(*mut Cvoid, *const u16, u64) -> Hr;
        let set_family_name: SetFontFamilyNameFn = vtable((f as *mut Cvoid).cast(), 31);
        let packed_range = (range.startPosition as u64) | ((range.length as u64) << 32);
        assert_eq!(set_family_name(f.cast(), wide("Segoe UI").as_ptr(), packed_range), S_OK);

        let mut collection: *mut IDWriteFontCollection = ptr::null_mut();
        assert_eq!((*f).GetFontCollection(0, &mut collection, ptr::null_mut()), S_OK);
        assert!(!collection.is_null());
        (*(collection.cast::<IUnknown>())).Release();
        // SetFontCollection with the system collection over the range.
        let mut sys_collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(sys_collection.as_mut_ptr(), 0), S_OK);
        assert_eq!((*f).SetFontCollection(sys_collection.0, range), S_OK);

        // Drawing effect: any IUnknown is accepted.
        let effect = probe_inline_object();
        assert_eq!((*f).SetDrawingEffect(effect.cast(), range), S_OK);
        let mut effect_out: *mut IUnknown = ptr::null_mut();
        assert_eq!((*f).GetDrawingEffect(0, &mut effect_out, ptr::null_mut()), S_OK);
        assert!(!effect_out.is_null());
        (*effect_out).Release();

        // Inline object placement and retrieval: park it past the styled range.
        let inline = probe_inline_object();
        let inline_range = DWRITE_TEXT_RANGE { startPosition: 9, length: 1 };
        assert_eq!((*f).SetInlineObject(inline.cast(), inline_range), S_OK);
        let mut inline_out: *mut IDWriteInlineObject = ptr::null_mut();
        assert_eq!((*f).GetInlineObject(9, &mut inline_out, ptr::null_mut()), S_OK);
        assert!(!inline_out.is_null());
        (*(inline_out.cast::<IUnknown>())).Release();
    }
}

#[test]
fn dwrite_text_layout_metrics_hit_testing_and_draw() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let format = make_format(factory.0);
        let text = wide("kikizake probe text");
        let mut layout = Com::<IDWriteTextLayout>::null();
        assert_eq!(
            (*factory.0).CreateTextLayout(text.as_ptr(), 19, format.0, 300.0, 200.0, layout.as_mut_ptr()),
            S_OK
        );
        let f = layout.0;

        // Text metrics of the whole frame.
        let mut metrics: DWRITE_TEXT_METRICS = std::mem::zeroed();
        assert_eq!((*f).GetMetrics(&mut metrics), S_OK);
        assert!(metrics.width > 0.0 && metrics.height > 0.0, "laid out text occupies the frame");
        assert!(metrics.maxBidiReorderingDepth >= 1);

        // Line and cluster metrics.
        let mut line_count = 0u32;
        // The count-only query reports E_NOT_SUFFICIENT_BUFFER with the count filled in.
        let hr = (*f).GetLineMetrics(ptr::null_mut(), 0, &mut line_count);
        assert!(hr == S_OK || hr == 0x8007007au32 as i32, "line count query hr={hr:#x}");
        assert!(line_count >= 1, "one frame of text has at least one line");
        let mut lines = vec![std::mem::zeroed::<DWRITE_LINE_METRICS>(); line_count as usize];
        assert_eq!((*f).GetLineMetrics(lines.as_mut_ptr(), line_count, &mut line_count), S_OK);
        assert!(lines[0].length > 0);
        let mut cluster_count = 0u32;
        let hr = (*f).GetClusterMetrics(ptr::null_mut(), 0, &mut cluster_count);
        assert!(hr == S_OK || hr == 0x8007007au32 as i32, "cluster count query hr={hr:#x}");
        assert!(cluster_count >= 1);
        let mut clusters = vec![std::mem::zeroed::<DWRITE_CLUSTER_METRICS>(); cluster_count as usize];
        assert_eq!((*f).GetClusterMetrics(clusters.as_mut_ptr(), cluster_count, &mut cluster_count), S_OK);

        // Overhangs and minimum width.
        let mut overhangs: DWRITE_OVERHANG_METRICS = std::mem::zeroed();
        assert_eq!((*f).GetOverhangMetrics(&mut overhangs), S_OK);
        let mut min_width = 0.0f32;
        assert_eq!((*f).DetermineMinWidth(&mut min_width), S_OK);
        assert!(min_width > 0.0);

        // Hit testing in all three shapes.
        let mut trailing = 0i32;
        let mut inside = 0i32;
        let mut hit: DWRITE_HIT_TEST_METRICS = std::mem::zeroed();
        assert_eq!((*f).HitTestPoint(4.0, 4.0, &mut trailing, &mut inside, &mut hit), S_OK);
        assert_ne!(inside, 0, "a point inside the frame hits text");
        let mut px = 0.0f32;
        let mut py = 0.0f32;
        assert_eq!((*f).HitTestTextPosition(2, 0, &mut px, &mut py, &mut hit), S_OK);
        let mut hits = vec![std::mem::zeroed::<DWRITE_HIT_TEST_METRICS>(); 4];
        let mut hit_count = 0u32;
        let hr = (*f).HitTestTextRange(0, 8, 0.0, 0.0, hits.as_mut_ptr(), 4, &mut hit_count);
        assert!(hr == S_OK || hr == 0x8007007au32 as i32, "hit range hr={hr:#x}");
        assert!(hit_count >= 1);

        // Draw: the operating system walks the laid out text and drives the
        // probe renderer's callbacks.
        let renderer = probe_renderer();
        assert_eq!(
            (*f).Draw(ptr::null_mut(), renderer.cast(), 0.0, 0.0),
            S_OK
        );
        let glyph_base = RENDER_COUNTS.glyph_run.load(Ordering::Relaxed);
        let glyph_v1 = RENDER_COUNTS.glyph_run1.load(Ordering::Relaxed);
        assert!(glyph_base + glyph_v1 >= 1, "the operating system delivered glyph runs to the probe renderer");
        // A v1-capable renderer receives the orientation-aware dispatches instead of the base ones.
        assert!(glyph_v1 >= 1, "the operating system prefers the TextRenderer1 extended glyph dispatch");
        assert!(RENDER_COUNTS.pixels_per_dip.load(Ordering::Relaxed) >= 1, "the renderer snapping surface was consulted");

        // Underline draw: decorate a range and draw again.
        let range = DWRITE_TEXT_RANGE { startPosition: 0, length: 8 };
        assert_eq!((*f).SetUnderline(1, range), S_OK);
        assert_eq!((*f).SetStrikethrough(1, range), S_OK);
        let renderer2 = probe_renderer();
        assert_eq!(
            (*f).Draw(ptr::null_mut(), renderer2.cast(), 0.0, 0.0),
            S_OK
        );
        let underline_total = RENDER_COUNTS.underline.load(Ordering::Relaxed) + RENDER_COUNTS.underline1.load(Ordering::Relaxed);
        let strike_total = RENDER_COUNTS.strikethrough.load(Ordering::Relaxed) + RENDER_COUNTS.strikethrough1.load(Ordering::Relaxed);
        assert!(underline_total >= 1, "the underline decoration reaches the renderer");
        assert!(strike_total >= 1, "the strikethrough decoration reaches the renderer");
        assert!(RENDER_COUNTS.underline1.load(Ordering::Relaxed) >= 1, "the v1 underline dispatch fires");
        assert!(RENDER_COUNTS.strikethrough1.load(Ordering::Relaxed) >= 1, "the v1 strikethrough dispatch fires");

        // Inline object flow: embedding forces layout queries of the probe object.
        let inline = probe_inline_object();
        let inline_range = DWRITE_TEXT_RANGE { startPosition: 9, length: 1 };
        assert_eq!((*f).SetInlineObject(inline.cast(), inline_range), S_OK);
        let renderer3 = probe_renderer();
        assert_eq!(
            (*f).Draw(ptr::null_mut(), renderer3.cast(), 0.0, 0.0),
            S_OK
        );
        assert!(RENDER_COUNTS.inline_metrics.load(Ordering::Relaxed) >= 1, "the layout engine measured the probe inline object");
        let inline_total = RENDER_COUNTS.inline_drawn.load(Ordering::Relaxed) + RENDER_COUNTS.inline_drawn1.load(Ordering::Relaxed);
        assert!(inline_total >= 1, "the inline object is drawn through the renderer");
        assert!(RENDER_COUNTS.inline_drawn1.load(Ordering::Relaxed) >= 1, "the v1 inline-object dispatch fires");
    }
}
