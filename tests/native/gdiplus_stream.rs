#![cfg(windows)]
#![allow(dead_code)]

use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use winapi::Interface;
use winapi::shared::guiddef::GUID;
use winapi::shared::ntdef::{LARGE_INTEGER, ULARGE_INTEGER};
use winapi::shared::winerror::{
    E_NOINTERFACE, E_NOTIMPL, E_POINTER, HRESULT, S_OK, STG_E_INVALIDFUNCTION,
};
use winapi::um::objidlbase::{ISequentialStream, IStream, STATSTG};
use winapi::um::unknwnbase::IUnknown;

const IID_IIMAGEBYTES: GUID = GUID {
    Data1: 0x025d1823,
    Data2: 0x6c7d,
    Data3: 0x447b,
    Data4: [0xbb, 0xdb, 0xa3, 0xcb, 0xc3, 0xdf, 0xa2, 0xfc],
};

pub struct SharedImageBytes {
    data: Vec<u8>,
    pub imagebytes_qi_calls: AtomicUsize,
    pub count_bytes_calls: AtomicUsize,
    pub lock_bytes_calls: AtomicUsize,
    pub unlock_bytes_calls: AtomicUsize,
}

#[repr(C)]
struct BytesInterface {
    vtbl: &'static BytesVtbl,
    owner: *mut MemoryImageStream,
}

#[repr(C)]
pub struct MemoryImageStream {
    stream_vtbl: &'static StreamVtbl,
    bytes: BytesInterface,
    refcount: AtomicUsize,
    position: AtomicUsize,
    shared: Arc<SharedImageBytes>,
    read_enabled: bool,
}

type QueryInterfaceFn =
    unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
type AddRefFn = unsafe extern "system" fn(*mut c_void) -> u32;
type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

#[repr(C)]
struct StreamVtbl {
    query_interface: QueryInterfaceFn,
    add_ref: AddRefFn,
    release: ReleaseFn,
    read: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut u32) -> HRESULT,
    write: unsafe extern "system" fn(*mut c_void, *const c_void, u32, *mut u32) -> HRESULT,
    seek:
        unsafe extern "system" fn(*mut c_void, LARGE_INTEGER, u32, *mut ULARGE_INTEGER) -> HRESULT,
    set_size: unsafe extern "system" fn(*mut c_void, ULARGE_INTEGER) -> HRESULT,
    copy_to: unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        ULARGE_INTEGER,
        *mut ULARGE_INTEGER,
        *mut ULARGE_INTEGER,
    ) -> HRESULT,
    commit: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
    revert: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    lock_region:
        unsafe extern "system" fn(*mut c_void, ULARGE_INTEGER, ULARGE_INTEGER, u32) -> HRESULT,
    unlock_region:
        unsafe extern "system" fn(*mut c_void, ULARGE_INTEGER, ULARGE_INTEGER, u32) -> HRESULT,
    stat: unsafe extern "system" fn(*mut c_void, *mut STATSTG, u32) -> HRESULT,
    clone: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
struct BytesVtbl {
    query_interface: QueryInterfaceFn,
    add_ref: AddRefFn,
    release: ReleaseFn,
    count_bytes: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
    lock_bytes: unsafe extern "system" fn(*mut c_void, u32, u32, *mut *const c_void) -> HRESULT,
    unlock_bytes: unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32) -> HRESULT,
}

fn guid_eq(a: &GUID, b: &GUID) -> bool {
    a.Data1 == b.Data1 && a.Data2 == b.Data2 && a.Data3 == b.Data3 && a.Data4 == b.Data4
}

fn stream(this: *mut c_void) -> &'static MemoryImageStream {
    unsafe { &*this.cast::<MemoryImageStream>() }
}

fn owner_from_bytes(this: *mut c_void) -> *mut MemoryImageStream {
    unsafe { (*this.cast::<BytesInterface>()).owner }
}

unsafe fn qi_impl(object: &MemoryImageStream, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    unsafe { *ppv = ptr::null_mut() };
    if riid.is_null() {
        return E_NOINTERFACE;
    }
    let iid = unsafe { &*riid };
    let base = object as *const MemoryImageStream as *mut c_void;
    let chosen = if guid_eq(iid, &IUnknown::uuidof())
        || guid_eq(iid, &IStream::uuidof())
        || guid_eq(iid, &ISequentialStream::uuidof())
    {
        base
    } else if guid_eq(iid, &IID_IIMAGEBYTES) {
        object
            .shared
            .imagebytes_qi_calls
            .fetch_add(1, Ordering::SeqCst);
        unsafe { &raw const (*base.cast::<MemoryImageStream>()).bytes as *mut c_void }
    } else {
        return E_NOINTERFACE;
    };
    object.refcount.fetch_add(1, Ordering::SeqCst);
    unsafe { *ppv = chosen };
    S_OK
}

unsafe extern "system" fn stream_qi(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    unsafe { qi_impl(stream(this), riid, ppv) }
}

unsafe extern "system" fn bytes_qi(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let owner = owner_from_bytes(this);
    unsafe { qi_impl(&*owner, riid, ppv) }
}

unsafe extern "system" fn stream_addref(this: *mut c_void) -> u32 {
    (stream(this).refcount.fetch_add(1, Ordering::SeqCst) + 1) as u32
}

unsafe extern "system" fn bytes_addref(this: *mut c_void) -> u32 {
    let owner = owner_from_bytes(this);
    ((unsafe { &*owner }).refcount.fetch_add(1, Ordering::SeqCst) + 1) as u32
}

unsafe fn release_owner(owner: *mut MemoryImageStream) -> u32 {
    let old = unsafe { (&*owner).refcount.fetch_sub(1, Ordering::SeqCst) };
    if old <= 1 {
        unsafe { drop(Box::from_raw(owner)) };
        0
    } else {
        (old - 1) as u32
    }
}

unsafe extern "system" fn stream_release(this: *mut c_void) -> u32 {
    unsafe { release_owner(this.cast()) }
}

unsafe extern "system" fn bytes_release(this: *mut c_void) -> u32 {
    unsafe { release_owner(owner_from_bytes(this)) }
}

unsafe extern "system" fn stream_read(
    this: *mut c_void,
    pv: *mut c_void,
    cb: u32,
    pcb_read: *mut u32,
) -> HRESULT {
    if pv.is_null() && cb != 0 {
        return E_POINTER;
    }
    let object = stream(this);
    if !object.read_enabled {
        return E_NOTIMPL;
    }
    let len = object.shared.data.len();
    let pos = object.position.load(Ordering::SeqCst).min(len);
    let amount = (cb as usize).min(len - pos);
    if amount != 0 {
        unsafe {
            ptr::copy_nonoverlapping(
                object.shared.data.as_ptr().add(pos),
                pv.cast::<u8>(),
                amount,
            )
        };
    }
    object.position.store(pos + amount, Ordering::SeqCst);
    if !pcb_read.is_null() {
        unsafe { *pcb_read = amount as u32 };
    }
    S_OK
}

unsafe extern "system" fn stream_write(
    _this: *mut c_void,
    _pv: *const c_void,
    _cb: u32,
    _written: *mut u32,
) -> HRESULT {
    STG_E_INVALIDFUNCTION
}

unsafe extern "system" fn stream_seek(
    this: *mut c_void,
    move_by: LARGE_INTEGER,
    origin: u32,
    new_position: *mut ULARGE_INTEGER,
) -> HRESULT {
    let object = stream(this);
    let len = object.shared.data.len() as i64;
    let pos = object.position.load(Ordering::SeqCst) as i64;
    let delta = unsafe { *move_by.QuadPart() };
    let next = match origin {
        0 => delta,
        1 => pos.saturating_add(delta),
        2 => len.saturating_add(delta),
        _ => return E_NOTIMPL,
    };
    if next < 0 {
        return STG_E_INVALIDFUNCTION;
    }
    object.position.store(next as usize, Ordering::SeqCst);
    if !new_position.is_null() {
        unsafe { *(*new_position).QuadPart_mut() = next as u64 };
    }
    S_OK
}

unsafe extern "system" fn stream_set_size(_this: *mut c_void, _size: ULARGE_INTEGER) -> HRESULT {
    STG_E_INVALIDFUNCTION
}

unsafe extern "system" fn stream_copy_to(
    this: *mut c_void,
    target: *mut c_void,
    count: ULARGE_INTEGER,
    bytes_read: *mut ULARGE_INTEGER,
    bytes_written: *mut ULARGE_INTEGER,
) -> HRESULT {
    if target.is_null() {
        return E_POINTER;
    }
    let mut remaining = unsafe { *count.QuadPart() };
    let stream_target = target.cast::<IStream>();
    let mut total_read = 0u64;
    let mut total_written = 0u64;
    let mut buf = vec![0u8; 64 * 1024];
    while remaining != 0 {
        let chunk = remaining.min(buf.len() as u64) as u32;
        let mut read = 0u32;
        let hr = unsafe { stream_read(this, buf.as_mut_ptr().cast(), chunk, &mut read) };
        if hr != S_OK {
            return hr;
        }
        total_read += read as u64;
        let mut offset = 0usize;
        while offset < read as usize {
            let mut written = 0u32;
            let write_hr = unsafe {
                (*stream_target).Write(
                    buf.as_ptr().add(offset).cast(),
                    read - offset as u32,
                    &mut written,
                )
            };
            if write_hr != S_OK {
                return write_hr;
            }
            if written == 0 {
                break;
            }
            offset += written as usize;
            total_written += written as u64;
        }
        if read < chunk || read as usize != offset {
            break;
        }
        remaining -= chunk as u64;
    }
    if !bytes_read.is_null() {
        unsafe { *(*bytes_read).QuadPart_mut() = total_read };
    }
    if !bytes_written.is_null() {
        unsafe { *(*bytes_written).QuadPart_mut() = total_written };
    }
    S_OK
}

unsafe extern "system" fn stream_commit(_this: *mut c_void, _flags: u32) -> HRESULT {
    S_OK
}

unsafe extern "system" fn stream_revert(_this: *mut c_void) -> HRESULT {
    S_OK
}

unsafe extern "system" fn stream_lock_region(
    _this: *mut c_void,
    _offset: ULARGE_INTEGER,
    _count: ULARGE_INTEGER,
    _kind: u32,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn stream_unlock_region(
    _this: *mut c_void,
    _offset: ULARGE_INTEGER,
    _count: ULARGE_INTEGER,
    _kind: u32,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn stream_stat(
    this: *mut c_void,
    out: *mut STATSTG,
    _flags: u32,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    unsafe { ptr::write_bytes(out, 0, 1) };
    unsafe {
        (*out).type_ = 2;
        *(*out).cbSize.QuadPart_mut() = stream(this).shared.data.len() as u64;
        (*out).grfMode = 0x8000_0000;
    }
    S_OK
}

unsafe extern "system" fn stream_clone(this: *mut c_void, out: *mut *mut c_void) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    let cloned =
        memory_image_stream_from_shared(stream(this).shared.clone(), stream(this).read_enabled);
    unsafe { *out = cloned.0 };
    S_OK
}

unsafe extern "system" fn bytes_count(this: *mut c_void, count: *mut u32) -> HRESULT {
    if count.is_null() {
        return E_POINTER;
    }
    let owner = owner_from_bytes(this);
    let object = unsafe { &*owner };
    object
        .shared
        .count_bytes_calls
        .fetch_add(1, Ordering::SeqCst);
    unsafe { *count = object.shared.data.len() as u32 };
    S_OK
}

unsafe extern "system" fn bytes_lock(
    this: *mut c_void,
    count: u32,
    offset: u32,
    out: *mut *const c_void,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    let owner = owner_from_bytes(this);
    let object = unsafe { &*owner };
    if (offset as usize)
        .checked_add(count as usize)
        .is_none_or(|end| end > object.shared.data.len())
    {
        unsafe { *out = ptr::null() };
        return STG_E_INVALIDFUNCTION;
    }
    object
        .shared
        .lock_bytes_calls
        .fetch_add(1, Ordering::SeqCst);
    unsafe { *out = object.shared.data.as_ptr().add(offset as usize).cast() };
    S_OK
}

unsafe extern "system" fn bytes_unlock(
    this: *mut c_void,
    data: *const c_void,
    count: u32,
    offset: u32,
) -> HRESULT {
    let owner = owner_from_bytes(this);
    let object = unsafe { &*owner };
    if data.is_null()
        || (offset as usize)
            .checked_add(count as usize)
            .is_none_or(|end| end > object.shared.data.len())
    {
        return STG_E_INVALIDFUNCTION;
    }
    let expected = unsafe { object.shared.data.as_ptr().add(offset as usize).cast() };
    if expected != data {
        return STG_E_INVALIDFUNCTION;
    }
    object
        .shared
        .unlock_bytes_calls
        .fetch_add(1, Ordering::SeqCst);
    S_OK
}

static STREAM_VTBL: StreamVtbl = StreamVtbl {
    query_interface: stream_qi,
    add_ref: stream_addref,
    release: stream_release,
    read: stream_read,
    write: stream_write,
    seek: stream_seek,
    set_size: stream_set_size,
    copy_to: stream_copy_to,
    commit: stream_commit,
    revert: stream_revert,
    lock_region: stream_lock_region,
    unlock_region: stream_unlock_region,
    stat: stream_stat,
    clone: stream_clone,
};

static BYTES_VTBL: BytesVtbl = BytesVtbl {
    query_interface: bytes_qi,
    add_ref: bytes_addref,
    release: bytes_release,
    count_bytes: bytes_count,
    lock_bytes: bytes_lock,
    unlock_bytes: bytes_unlock,
};

fn memory_image_stream_from_shared(
    shared: Arc<SharedImageBytes>,
    read_enabled: bool,
) -> (*mut c_void, Arc<SharedImageBytes>) {
    let mut object = Box::new(MemoryImageStream {
        stream_vtbl: &STREAM_VTBL,
        bytes: BytesInterface {
            vtbl: &BYTES_VTBL,
            owner: ptr::null_mut(),
        },
        refcount: AtomicUsize::new(1),
        position: AtomicUsize::new(0),
        shared: shared.clone(),
        read_enabled,
    });
    object.bytes.owner = object.as_mut();
    (Box::into_raw(object).cast(), shared)
}

pub fn memory_image_stream(bytes: &[u8]) -> (*mut c_void, Arc<SharedImageBytes>) {
    memory_image_stream_from_shared(
        Arc::new(SharedImageBytes {
            data: bytes.to_vec(),
            imagebytes_qi_calls: AtomicUsize::new(0),
            count_bytes_calls: AtomicUsize::new(0),
            lock_bytes_calls: AtomicUsize::new(0),
            unlock_bytes_calls: AtomicUsize::new(0),
        }),
        true,
    )
}

pub unsafe fn release_stream(stream: *mut c_void) -> u32 {
    unsafe { stream_release(stream) }
}

#[allow(non_snake_case)]
pub unsafe fn CountBytes(bytes: *mut c_void, count: *mut u32) -> HRESULT {
    unsafe { bytes_count(bytes, count) }
}

#[allow(non_snake_case)]
pub unsafe fn LockBytes(
    bytes: *mut c_void,
    count: u32,
    offset: u32,
    out: *mut *const c_void,
) -> HRESULT {
    unsafe { bytes_lock(bytes, count, offset, out) }
}

#[allow(non_snake_case)]
pub unsafe fn UnlockBytes(
    bytes: *mut c_void,
    data: *const c_void,
    count: u32,
    offset: u32,
) -> HRESULT {
    unsafe { bytes_unlock(bytes, data, count, offset) }
}

pub fn exercise_iimagebytes(stream: *mut c_void) -> (u32, u8) {
    unsafe {
        let object = stream.cast::<MemoryImageStream>();
        let bytes = (&raw mut (*object).bytes).cast::<c_void>();
        let mut count = 0u32;
        assert_eq!(CountBytes(bytes, &mut count), S_OK);
        let mut data = ptr::null();
        assert_eq!(LockBytes(bytes, count, 0, &mut data), S_OK);
        assert!(!data.is_null());
        let first = *data.cast::<u8>();
        assert_eq!(UnlockBytes(bytes, data, count, 0), S_OK);
        (count, first)
    }
}
