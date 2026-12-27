#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::{
    CloseHandle, E_NOINTERFACE, E_POINTER, GENERIC_READ, HANDLE, INVALID_HANDLE_VALUE, S_OK,
};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAG_OVERLAPPED, OPEN_EXISTING};
use windows_sys::Win32::System::Threading::*;

const IID_IUNKNOWN: GUID = GUID::from_u128(0x00000000_0000_0000_c000_000000000046);
const IID_RTWQ_ASYNC_CALLBACK: GUID = GUID::from_u128(0xa27003cf_2354_4f2a_8d6a_ab7cff15437e);
const IID_RTWQ_PLATFORM_EVENTS: GUID = GUID::from_u128(0x63d9255a_7ff1_4b61_8faf_ed6460dacf2b);

type QueryInterfaceFn = unsafe extern "system" fn(
    *mut core::ffi::c_void,
    *const GUID,
    *mut *mut core::ffi::c_void,
) -> HRESULT;
type AddRefFn = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;
type ReleaseFn = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;

#[repr(C)]
struct IUnknownVtbl {
    query_interface: QueryInterfaceFn,
    add_ref: AddRefFn,
    release: ReleaseFn,
}

#[repr(C)]
struct RtwqAsyncCallbackVtbl {
    base: IUnknownVtbl,
    get_parameters:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32, *mut u32) -> HRESULT,
    invoke: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> HRESULT,
}

#[repr(C)]
struct RtwqPlatformEventsVtbl {
    base: IUnknownVtbl,
    initialization_complete: unsafe extern "system" fn(*mut core::ffi::c_void) -> HRESULT,
    shutdown_start: unsafe extern "system" fn(*mut core::ffi::c_void) -> HRESULT,
    shutdown_complete: unsafe extern "system" fn(*mut core::ffi::c_void) -> HRESULT,
}

#[repr(C)]
struct ComObjectHeader {
    vtable: *const core::ffi::c_void,
    refcount: AtomicU32,
}

impl ComObjectHeader {
    fn new(vtable: *const core::ffi::c_void) -> Self {
        Self {
            vtable,
            refcount: AtomicU32::new(1),
        }
    }
}

fn guid_eq(left: &GUID, right: &GUID) -> bool {
    left.data1 == right.data1
        && left.data2 == right.data2
        && left.data3 == right.data3
        && left.data4 == right.data4
}

unsafe extern "system" fn com_add_ref(this: *mut core::ffi::c_void) -> u32 {
    unsafe {
        let header = &*(this as *const ComObjectHeader);
        header.refcount.fetch_add(1, Ordering::SeqCst) + 1
    }
}

unsafe extern "system" fn com_release(this: *mut core::ffi::c_void) -> u32 {
    unsafe {
        let header = &*(this as *const ComObjectHeader);
        header.refcount.fetch_sub(1, Ordering::SeqCst) - 1
    }
}

unsafe fn query_com_interface(
    this: *mut core::ffi::c_void,
    iid: *const GUID,
    out: *mut *mut core::ffi::c_void,
    interface_iid: &GUID,
) -> HRESULT {
    unsafe {
        if out.is_null() {
            return E_POINTER;
        }
        *out = ptr::null_mut();
        if iid.is_null() {
            return E_NOINTERFACE;
        }
        let iid = &*iid;
        if !guid_eq(iid, &IID_IUNKNOWN) && !guid_eq(iid, interface_iid) {
            return E_NOINTERFACE;
        }
        *out = this;
        com_add_ref(this);
        S_OK
    }
}

#[repr(C)]
struct RtwqCallbackProbe {
    header: ComObjectHeader,
    invocations: AtomicUsize,
    queue: AtomicU32,
    end_register_on_invoke: bool,
    end_register_status: AtomicI32,
    end_register_task: AtomicU32,
}

impl RtwqCallbackProbe {
    fn new(end_register_on_invoke: bool) -> Self {
        Self {
            header: ComObjectHeader::new(
                &raw const RTWQ_CALLBACK_VTABLE as *const _ as *const core::ffi::c_void,
            ),
            invocations: AtomicUsize::new(0),
            queue: AtomicU32::new(0),
            end_register_on_invoke,
            end_register_status: AtomicI32::new(0),
            end_register_task: AtomicU32::new(0),
        }
    }
}

unsafe extern "system" fn callback_query_interface(
    this: *mut core::ffi::c_void,
    iid: *const GUID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    unsafe { query_com_interface(this, iid, out, &IID_RTWQ_ASYNC_CALLBACK) }
}

unsafe extern "system" fn callback_get_parameters(
    this: *mut core::ffi::c_void,
    pdwflags: *mut u32,
    pdwqueue: *mut u32,
) -> HRESULT {
    unsafe {
        let probe = &*(this as *const RtwqCallbackProbe);
        if !pdwflags.is_null() {
            *pdwflags = 0;
        }
        if !pdwqueue.is_null() {
            *pdwqueue = probe.queue.load(Ordering::SeqCst);
        }
        S_OK
    }
}

unsafe extern "system" fn callback_invoke(
    this: *mut core::ffi::c_void,
    result: *mut core::ffi::c_void,
) -> HRESULT {
    unsafe {
        let probe = &*(this as *const RtwqCallbackProbe);
        if probe.end_register_on_invoke {
            if result.is_null() {
                probe.end_register_status.store(-2, Ordering::SeqCst);
            } else {
                let mut task = 0u32;
                let status = RtwqEndRegisterWorkQueueWithMMCSS(result, &mut task);
                if status >= 0 {
                    probe.end_register_task.store(task, Ordering::SeqCst);
                    probe.end_register_status.store(1, Ordering::SeqCst);
                } else {
                    probe.end_register_status.store(-1, Ordering::SeqCst);
                }
            }
        }
        probe.invocations.fetch_add(1, Ordering::SeqCst);
        S_OK
    }
}

static RTWQ_CALLBACK_VTABLE: RtwqAsyncCallbackVtbl = RtwqAsyncCallbackVtbl {
    base: IUnknownVtbl {
        query_interface: callback_query_interface,
        add_ref: com_add_ref,
        release: com_release,
    },
    get_parameters: callback_get_parameters,
    invoke: callback_invoke,
};

#[repr(C)]
struct RtwqPlatformEventsProbe {
    header: ComObjectHeader,
    initialization_complete: AtomicUsize,
    shutdown_start: AtomicUsize,
    shutdown_complete: AtomicUsize,
}

impl RtwqPlatformEventsProbe {
    fn new() -> Self {
        Self {
            header: ComObjectHeader::new(
                &raw const RTWQ_PLATFORM_EVENTS_VTABLE as *const _ as *const core::ffi::c_void,
            ),
            initialization_complete: AtomicUsize::new(0),
            shutdown_start: AtomicUsize::new(0),
            shutdown_complete: AtomicUsize::new(0),
        }
    }
}

unsafe extern "system" fn platform_events_query_interface(
    this: *mut core::ffi::c_void,
    iid: *const GUID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    unsafe { query_com_interface(this, iid, out, &IID_RTWQ_PLATFORM_EVENTS) }
}

unsafe extern "system" fn platform_initialization_complete(
    this: *mut core::ffi::c_void,
) -> HRESULT {
    unsafe {
        (&*(this as *const RtwqPlatformEventsProbe))
            .initialization_complete
            .fetch_add(1, Ordering::SeqCst);
        S_OK
    }
}

unsafe extern "system" fn platform_shutdown_start(this: *mut core::ffi::c_void) -> HRESULT {
    unsafe {
        (&*(this as *const RtwqPlatformEventsProbe))
            .shutdown_start
            .fetch_add(1, Ordering::SeqCst);
        S_OK
    }
}

unsafe extern "system" fn platform_shutdown_complete(this: *mut core::ffi::c_void) -> HRESULT {
    unsafe {
        (&*(this as *const RtwqPlatformEventsProbe))
            .shutdown_complete
            .fetch_add(1, Ordering::SeqCst);
        S_OK
    }
}

static RTWQ_PLATFORM_EVENTS_VTABLE: RtwqPlatformEventsVtbl = RtwqPlatformEventsVtbl {
    base: IUnknownVtbl {
        query_interface: platform_events_query_interface,
        add_ref: com_add_ref,
        release: com_release,
    },
    initialization_complete: platform_initialization_complete,
    shutdown_start: platform_shutdown_start,
    shutdown_complete: platform_shutdown_complete,
};

static PERIODIC_CALLBACKS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn periodic_callback(_context: *mut core::ffi::c_void) {
    PERIODIC_CALLBACKS.fetch_add(1, Ordering::SeqCst);
}

unsafe fn release_unknown(object: *mut core::ffi::c_void) {
    unsafe {
        if !object.is_null() {
            let vtable = *(object as *const *const IUnknownVtbl);
            ((*vtable).release)(object);
        }
    }
}

fn assert_com_interface(object: *mut core::ffi::c_void, iid: &GUID) {
    unsafe {
        let vtable = *(object as *const *const IUnknownVtbl);
        let mut out = ptr::null_mut();
        assert_eq!(((*vtable).query_interface)(object, iid, &mut out), S_OK);
        assert_eq!(out, object);
        ((*vtable).release)(out);
    }
}

fn assert_hresult(status: HRESULT, name: &str) {
    assert!(status >= 0, "{name} failed with HRESULT {status:#010x}");
}

fn wait_for_count(counter: &AtomicUsize, expected: usize) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if counter.load(Ordering::SeqCst) >= expected {
            return;
        }
        std::thread::yield_now();
    }
    panic!("RTWQ callback count did not reach {expected}");
}

fn wide_path(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn audio_class() -> Vec<u16> {
    wide_path("Audio")
}

#[test]
fn rtwq_platform_workqueues_callbacks_deadlines_and_mmcss_are_exercised() {
    unsafe {
        let events_object = Box::new(RtwqPlatformEventsProbe::new());
        let events = Box::as_ptr(&events_object) as *mut core::ffi::c_void;
        assert_com_interface(events, &IID_IUNKNOWN);
        assert_com_interface(events, &IID_RTWQ_PLATFORM_EVENTS);
        assert_hresult(
            RtwqRegisterPlatformEvents(events),
            "RtwqRegisterPlatformEvents",
        );
        assert_hresult(RtwqStartup(), "RtwqStartup");
        assert_hresult(RtwqLockPlatform(), "RtwqLockPlatform");
        assert_hresult(RtwqUnlockPlatform(), "RtwqUnlockPlatform");

        let audio = audio_class();
        let mut platform_task = 0u32;
        assert_hresult(
            RtwqRegisterPlatformWithMMCSS(audio.as_ptr(), &mut platform_task, 0),
            "RtwqRegisterPlatformWithMMCSS",
        );
        assert_hresult(
            RtwqUnregisterPlatformFromMMCSS(),
            "RtwqUnregisterPlatformFromMMCSS",
        );

        let mut queue = 0u32;
        assert_hresult(
            RtwqAllocateWorkQueue(RTWQ_STANDARD_WORKQUEUE, &mut queue),
            "RtwqAllocateWorkQueue",
        );
        assert_hresult(RtwqLockWorkQueue(queue), "RtwqLockWorkQueue");
        assert_hresult(RtwqSetLongRunning(queue, 1), "RtwqSetLongRunning enable");
        assert_hresult(RtwqSetLongRunning(queue, 0), "RtwqSetLongRunning disable");
        let mut serial_queue = 0u32;
        assert_hresult(
            RtwqAllocateSerialWorkQueue(queue, &mut serial_queue),
            "RtwqAllocateSerialWorkQueue",
        );
        assert_hresult(
            RtwqUnlockWorkQueue(serial_queue),
            "RtwqUnlockWorkQueue serial",
        );

        let callback_object = Box::new(RtwqCallbackProbe::new(false));
        callback_object.queue.store(queue, Ordering::SeqCst);
        let callback = Box::as_ptr(&callback_object) as *mut core::ffi::c_void;
        assert_com_interface(callback, &IID_IUNKNOWN);
        assert_com_interface(callback, &IID_RTWQ_ASYNC_CALLBACK);
        let mut result = ptr::null_mut();
        assert_hresult(
            RtwqCreateAsyncResult(ptr::null_mut(), callback, ptr::null_mut(), &mut result),
            "RtwqCreateAsyncResult",
        );
        assert!(!result.is_null());

        assert_hresult(RtwqPutWorkItem(queue, 0, result), "RtwqPutWorkItem");
        wait_for_count(&callback_object.invocations, 1);
        assert_hresult(RtwqInvokeCallback(result), "RtwqInvokeCallback");
        wait_for_count(&callback_object.invocations, 2);

        let mut key = 0u64;
        assert_hresult(
            RtwqScheduleWorkItem(result, -100_000_000, &mut key),
            "RtwqScheduleWorkItem",
        );
        assert_hresult(RtwqCancelWorkItem(key), "RtwqCancelWorkItem schedule");

        let event = CreateEventW(ptr::null(), 0, 0, ptr::null());
        assert!(!event.is_null());
        key = 0;
        assert_hresult(
            RtwqPutWaitingWorkItem(event, 0, result, &mut key),
            "RtwqPutWaitingWorkItem",
        );
        assert_ne!(SetEvent(event), 0);
        wait_for_count(&callback_object.invocations, 3);
        assert_ne!(CloseHandle(event), 0);

        let cancel_event = CreateEventW(ptr::null(), 0, 0, ptr::null());
        assert!(!cancel_event.is_null());
        key = 0;
        assert_hresult(
            RtwqPutWaitingWorkItem(cancel_event, 0, result, &mut key),
            "RtwqPutWaitingWorkItem cancel",
        );
        assert_hresult(RtwqCancelWorkItem(key), "RtwqCancelWorkItem wait");
        assert_ne!(CloseHandle(cancel_event), 0);

        PERIODIC_CALLBACKS.store(0, Ordering::SeqCst);
        let mut periodic_key = 0u32;
        assert_hresult(
            RtwqAddPeriodicCallback(Some(periodic_callback), ptr::null_mut(), &mut periodic_key),
            "RtwqAddPeriodicCallback",
        );
        wait_for_count(&PERIODIC_CALLBACKS, 1);
        assert_hresult(
            RtwqRemovePeriodicCallback(periodic_key),
            "RtwqRemovePeriodicCallback",
        );

        let mut deadline_request: HANDLE = ptr::null_mut();
        assert_hresult(
            RtwqSetDeadline(queue, 10_000_000, &mut deadline_request),
            "RtwqSetDeadline",
        );
        assert_hresult(RtwqCancelDeadline(deadline_request), "RtwqCancelDeadline");
        let mut deadline_request: HANDLE = ptr::null_mut();
        assert_hresult(
            RtwqSetDeadline2(queue, 10_000_000, 9_000_000, &mut deadline_request),
            "RtwqSetDeadline2",
        );
        assert_hresult(RtwqCancelDeadline(deadline_request), "RtwqCancelDeadline2");

        let path = std::env::temp_dir().join(format!("kikizake-rtwq-{}.txt", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        let wide = wide_path(&path.to_string_lossy());
        let file: HANDLE = CreateFileW(
            wide.as_ptr(),
            GENERIC_READ,
            0,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            ptr::null_mut(),
        );
        assert_ne!(file, INVALID_HANDLE_VALUE);
        let mut cookie: HANDLE = ptr::null_mut();
        assert_hresult(
            RtwqJoinWorkQueue(queue, file, &mut cookie),
            "RtwqJoinWorkQueue",
        );
        assert_hresult(RtwqUnjoinWorkQueue(queue, cookie), "RtwqUnjoinWorkQueue");
        assert_ne!(CloseHandle(file), 0);
        std::fs::remove_file(&path).unwrap();

        let mut shared_task = 0u32;
        let mut shared_queue = 0u32;
        assert_hresult(
            RtwqLockSharedWorkQueue(audio.as_ptr(), 0, &mut shared_task, &mut shared_queue),
            "RtwqLockSharedWorkQueue",
        );
        let mut class = [0u16; 64];
        let mut class_len = class.len() as u32;
        assert_hresult(
            RtwqGetWorkQueueMMCSSClass(shared_queue, class.as_mut_ptr(), &mut class_len),
            "RtwqGetWorkQueueMMCSSClass",
        );
        assert_eq!(String::from_utf16_lossy(&class[..5]), "Audio");
        let mut queried_task = 0u32;
        assert_hresult(
            RtwqGetWorkQueueMMCSSTaskId(shared_queue, &mut queried_task),
            "RtwqGetWorkQueueMMCSSTaskId",
        );
        assert_eq!(queried_task, shared_task);
        let mut priority = -1i32;
        assert_hresult(
            RtwqGetWorkQueueMMCSSPriority(shared_queue, &mut priority),
            "RtwqGetWorkQueueMMCSSPriority",
        );
        assert_eq!(priority, 0);
        assert_hresult(
            RtwqUnlockWorkQueue(shared_queue),
            "RtwqUnlockWorkQueue shared",
        );

        let completion_object = Box::new(RtwqCallbackProbe::new(true));
        completion_object.queue.store(queue, Ordering::SeqCst);
        let completion_callback = Box::as_ptr(&completion_object) as *mut core::ffi::c_void;
        assert_hresult(
            RtwqBeginRegisterWorkQueueWithMMCSS(
                queue,
                audio.as_ptr(),
                0,
                0,
                completion_callback,
                ptr::null_mut(),
            ),
            "RtwqBeginRegisterWorkQueueWithMMCSS",
        );
        wait_for_count(&completion_object.invocations, 1);
        let end_status = completion_object.end_register_status.load(Ordering::SeqCst);
        assert!(end_status == 1 || end_status == -1);

        let before_unregister = callback_object.invocations.load(Ordering::SeqCst);
        assert_hresult(
            RtwqBeginUnregisterWorkQueueWithMMCSS(queue, callback, ptr::null_mut()),
            "RtwqBeginUnregisterWorkQueueWithMMCSS",
        );
        wait_for_count(&callback_object.invocations, before_unregister + 1);

        release_unknown(result);
        assert_hresult(
            RtwqUnlockWorkQueue(queue),
            "RtwqUnlockWorkQueue queue first",
        );
        assert_hresult(
            RtwqUnlockWorkQueue(queue),
            "RtwqUnlockWorkQueue queue second",
        );
        assert_hresult(
            RtwqUnregisterPlatformEvents(events),
            "RtwqUnregisterPlatformEvents",
        );
        assert_hresult(RtwqShutdown(), "RtwqShutdown");

        drop(completion_object);
        drop(callback_object);
        drop(events_object);
    }
}
