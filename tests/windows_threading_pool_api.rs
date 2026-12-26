#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_IO_PENDING, FILETIME, GENERIC_READ, HANDLE, HMODULE,
    INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, FILE_FLAG_OVERLAPPED, OPEN_EXISTING,
};
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::System::IO::OVERLAPPED;

unsafe extern "system" {
    fn LoadLibraryW(lpfilename: windows_sys::core::PCWSTR) -> HMODULE;
}

struct CallbackProbe {
    calls: AtomicUsize,
    value: AtomicUsize,
    bytes: AtomicUsize,
}

impl CallbackProbe {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            value: AtomicUsize::new(usize::MAX),
            bytes: AtomicUsize::new(usize::MAX),
        }
    }
}

fn wait_for_callback_count(probe: &CallbackProbe, expected: usize) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if probe.calls.load(Ordering::SeqCst) >= expected {
            return;
        }
        std::thread::yield_now();
    }
    panic!("threadpool callback count did not reach {expected}");
}

fn wide_path(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn relative_filetime(value: i64) -> FILETIME {
    let bits = value as u64;
    FILETIME {
        dwLowDateTime: bits as u32,
        dwHighDateTime: (bits >> 32) as u32,
    }
}

unsafe extern "system" fn pool_simple_callback(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
) {
    let probe = unsafe { &*(context as *const CallbackProbe) };
    let may_run_long = unsafe { CallbackMayRunLong(instance) };
    probe.value.store(may_run_long as usize, Ordering::SeqCst);
    probe.calls.fetch_add(1, Ordering::SeqCst);
    unsafe { DisassociateCurrentThreadFromCallback(instance) };
}

unsafe extern "system" fn pool_work_callback(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _work: PTP_WORK,
) {
    unsafe { pool_simple_callback(instance, context) };
}

unsafe extern "system" fn pool_timer_callback(
    _instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _timer: PTP_TIMER,
) {
    unsafe { &*(context as *const CallbackProbe) }
        .calls
        .fetch_add(1, Ordering::SeqCst);
}

unsafe extern "system" fn pool_wait_callback(
    _instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _wait: PTP_WAIT,
    waitresult: u32,
) {
    let probe = unsafe { &*(context as *const CallbackProbe) };
    probe.value.store(waitresult as usize, Ordering::SeqCst);
    probe.calls.fetch_add(1, Ordering::SeqCst);
}

unsafe extern "system" fn pool_io_callback(
    _instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _overlapped: *mut core::ffi::c_void,
    ioresult: u32,
    numberofbytestransferred: usize,
    _io: PTP_IO,
) {
    let probe = unsafe { &*(context as *const CallbackProbe) };
    probe.value.store(ioresult as usize, Ordering::SeqCst);
    probe
        .bytes
        .store(numberofbytestransferred, Ordering::SeqCst);
    probe.calls.fetch_add(1, Ordering::SeqCst);
}

struct HandleCallbackContext {
    handle: HANDLE,
}

struct CriticalCallbackContext {
    critical: CRITICAL_SECTION,
}

struct ModuleCallbackContext {
    module: HMODULE,
}

unsafe extern "system" fn set_event_work_callback(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _work: PTP_WORK,
) {
    let context = unsafe { &*(context as *const HandleCallbackContext) };
    unsafe { SetEventWhenCallbackReturns(instance, context.handle) };
}

unsafe extern "system" fn release_mutex_work_callback(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _work: PTP_WORK,
) {
    let context = unsafe { &*(context as *const HandleCallbackContext) };
    if unsafe { WaitForSingleObject(context.handle, 1000) } == WAIT_OBJECT_0 {
        unsafe { ReleaseMutexWhenCallbackReturns(instance, context.handle) };
    }
}

unsafe extern "system" fn release_semaphore_work_callback(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _work: PTP_WORK,
) {
    let context = unsafe { &*(context as *const HandleCallbackContext) };
    unsafe { ReleaseSemaphoreWhenCallbackReturns(instance, context.handle, 1) };
}

unsafe extern "system" fn leave_critical_work_callback(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _work: PTP_WORK,
) {
    let context = context as *mut CriticalCallbackContext;
    unsafe {
        EnterCriticalSection(&mut (*context).critical);
        LeaveCriticalSectionWhenCallbackReturns(instance, &mut (*context).critical);
    }
}

unsafe extern "system" fn free_library_work_callback(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut core::ffi::c_void,
    _work: PTP_WORK,
) {
    let context = unsafe { &*(context as *const ModuleCallbackContext) };
    unsafe { FreeLibraryWhenCallbackReturns(instance, context.module) };
}

fn submit_work(callback: PTP_WORK_CALLBACK, context: *mut core::ffi::c_void) -> PTP_WORK {
    unsafe {
        let work = CreateThreadpoolWork(callback, context, ptr::null());
        assert_ne!(work, 0);
        SubmitThreadpoolWork(work);
        work
    }
}

fn finish_work(work: PTP_WORK) {
    unsafe {
        WaitForThreadpoolWorkCallbacks(work, 0);
        CloseThreadpoolWork(work);
    }
}

#[test]
fn threadpool_work_and_simple_callbacks_execute() {
    unsafe {
        let probe = CallbackProbe::new();
        let context = &raw const probe as *const CallbackProbe as *mut core::ffi::c_void;
        let work = CreateThreadpoolWork(Some(pool_work_callback), context, ptr::null());
        assert_ne!(work, 0);
        SubmitThreadpoolWork(work);
        wait_for_callback_count(&probe, 1);
        WaitForThreadpoolWorkCallbacks(work, 0);
        CloseThreadpoolWork(work);
        assert!(probe.value.load(Ordering::SeqCst) <= 1);

        let simple_probe = CallbackProbe::new();
        let simple_context =
            &raw const simple_probe as *const CallbackProbe as *mut core::ffi::c_void;
        assert_ne!(
            TrySubmitThreadpoolCallback(Some(pool_simple_callback), simple_context, ptr::null()),
            0
        );
        wait_for_callback_count(&simple_probe, 1);
        assert!(simple_probe.value.load(Ordering::SeqCst) <= 1);
    }
}

#[test]
fn threadpool_timer_and_wait_objects_execute() {
    unsafe {
        let timer_probe = CallbackProbe::new();
        let timer_context =
            &raw const timer_probe as *const CallbackProbe as *mut core::ffi::c_void;
        let timer = CreateThreadpoolTimer(Some(pool_timer_callback), timer_context, ptr::null());
        assert_ne!(timer, 0);
        assert_eq!(IsThreadpoolTimerSet(timer), 0);
        let due = relative_filetime(-10_000);
        assert_eq!(SetThreadpoolTimerEx(timer, &due, 0, 0), 0);
        assert_ne!(IsThreadpoolTimerSet(timer), 0);
        wait_for_callback_count(&timer_probe, 1);
        WaitForThreadpoolTimerCallbacks(timer, 0);
        SetThreadpoolTimer(timer, &due, 0, 0);
        wait_for_callback_count(&timer_probe, 2);
        WaitForThreadpoolTimerCallbacks(timer, 0);
        let _cancelled = SetThreadpoolTimerEx(timer, ptr::null(), 0, 0);
        assert_eq!(IsThreadpoolTimerSet(timer), 0);
        CloseThreadpoolTimer(timer);

        let wait_probe = CallbackProbe::new();
        let wait_context = &raw const wait_probe as *const CallbackProbe as *mut core::ffi::c_void;
        let wait = CreateThreadpoolWait(Some(pool_wait_callback), wait_context, ptr::null());
        assert_ne!(wait, 0);
        let event = CreateEventW(ptr::null(), 0, 0, ptr::null());
        assert!(!event.is_null());
        assert_eq!(
            SetThreadpoolWaitEx(wait, event, ptr::null(), ptr::null()),
            0
        );
        SetThreadpoolWait(wait, event, ptr::null());
        assert_ne!(SetEvent(event), 0);
        wait_for_callback_count(&wait_probe, 1);
        assert_eq!(
            wait_probe.value.load(Ordering::SeqCst),
            WAIT_OBJECT_0 as usize
        );
        let _cancelled_wait = SetThreadpoolWaitEx(wait, ptr::null_mut(), ptr::null(), ptr::null());
        WaitForThreadpoolWaitCallbacks(wait, 1);
        CloseThreadpoolWait(wait);
        assert_ne!(CloseHandle(event), 0);
    }
}

#[test]
fn threadpool_completion_io_reads_a_file_and_cancels_a_pending_start() {
    unsafe {
        let path = std::env::temp_dir().join(format!("kikizake-tpio-{}.txt", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        let wide = wide_path(&path.to_string_lossy());
        let file = CreateFileW(
            wide.as_ptr(),
            GENERIC_READ,
            0,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            ptr::null_mut(),
        );
        assert_ne!(file, INVALID_HANDLE_VALUE);

        let probe = CallbackProbe::new();
        let context = &raw const probe as *const CallbackProbe as *mut core::ffi::c_void;
        let io = CreateThreadpoolIo(file, Some(pool_io_callback), context, ptr::null());
        assert_ne!(io, 0);

        let mut overlapped = OVERLAPPED::default();
        let mut buffer = [0u8; 3];
        let mut read = 0u32;
        StartThreadpoolIo(io);
        if ReadFile(
            file,
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            &mut read,
            &mut overlapped,
        ) == 0
        {
            assert_eq!(GetLastError(), ERROR_IO_PENDING);
        }
        wait_for_callback_count(&probe, 1);
        assert_eq!(probe.value.load(Ordering::SeqCst), 0);
        assert_eq!(probe.bytes.load(Ordering::SeqCst), 3);
        assert_eq!(&buffer, b"abc");

        StartThreadpoolIo(io);
        CancelThreadpoolIo(io);
        WaitForThreadpoolIoCallbacks(io, 1);
        CloseThreadpoolIo(io);
        assert_ne!(CloseHandle(file), 0);
        std::fs::remove_file(&path).unwrap();
    }
}

#[test]
fn callback_return_cleanup_actions_release_their_objects() {
    unsafe {
        let event = CreateEventW(ptr::null(), 1, 0, ptr::null());
        assert!(!event.is_null());
        let event_context = HandleCallbackContext { handle: event };
        let work = submit_work(
            Some(set_event_work_callback),
            &raw const event_context as *const HandleCallbackContext as *mut core::ffi::c_void,
        );
        assert_eq!(WaitForSingleObject(event, 1000), WAIT_OBJECT_0);
        finish_work(work);
        assert_ne!(CloseHandle(event), 0);

        let mutex = CreateMutexW(ptr::null(), 0, ptr::null());
        assert!(!mutex.is_null());
        let mutex_context = HandleCallbackContext { handle: mutex };
        let work = submit_work(
            Some(release_mutex_work_callback),
            &raw const mutex_context as *const HandleCallbackContext as *mut core::ffi::c_void,
        );
        WaitForThreadpoolWorkCallbacks(work, 0);
        assert_eq!(WaitForSingleObject(mutex, 1000), WAIT_OBJECT_0);
        assert_ne!(ReleaseMutex(mutex), 0);
        CloseThreadpoolWork(work);
        assert_ne!(CloseHandle(mutex), 0);

        let semaphore = CreateSemaphoreW(ptr::null(), 0, 1, ptr::null());
        assert!(!semaphore.is_null());
        let semaphore_context = HandleCallbackContext { handle: semaphore };
        let work = submit_work(
            Some(release_semaphore_work_callback),
            &raw const semaphore_context as *const HandleCallbackContext as *mut core::ffi::c_void,
        );
        assert_eq!(WaitForSingleObject(semaphore, 1000), WAIT_OBJECT_0);
        finish_work(work);
        assert_ne!(CloseHandle(semaphore), 0);

        let mut critical_context = CriticalCallbackContext {
            critical: CRITICAL_SECTION::default(),
        };
        InitializeCriticalSection(&mut critical_context.critical);
        let work = submit_work(
            Some(leave_critical_work_callback),
            &raw mut critical_context as *mut core::ffi::c_void,
        );
        WaitForThreadpoolWorkCallbacks(work, 0);
        let mut entered = false;
        for _ in 0..1000 {
            if TryEnterCriticalSection(&mut critical_context.critical) != 0 {
                entered = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(entered);
        LeaveCriticalSection(&mut critical_context.critical);
        CloseThreadpoolWork(work);
        DeleteCriticalSection(&mut critical_context.critical);

        let module_name = wide_path("version.dll");
        let module = LoadLibraryW(module_name.as_ptr());
        assert!(!module.is_null());
        let module_context = ModuleCallbackContext { module };
        let work = submit_work(
            Some(free_library_work_callback),
            &raw const module_context as *const ModuleCallbackContext as *mut core::ffi::c_void,
        );
        finish_work(work);
    }
}

#[test]
fn custom_pool_limits_stack_settings_and_cleanup_groups_execute() {
    unsafe {
        let pool = CreateThreadpool(ptr::null());
        assert_ne!(pool, 0);
        SetThreadpoolThreadMaximum(pool, 4);
        assert_ne!(SetThreadpoolThreadMinimum(pool, 1), 0);

        let mut initial_stack = TP_POOL_STACK_INFORMATION::default();
        assert_ne!(QueryThreadpoolStackInformation(pool, &mut initial_stack), 0);
        assert!(initial_stack.StackReserve >= initial_stack.StackCommit);
        let requested_stack = TP_POOL_STACK_INFORMATION {
            StackReserve: 1024 * 1024,
            StackCommit: 64 * 1024,
        };
        assert_ne!(SetThreadpoolStackInformation(pool, &requested_stack), 0);
        let mut queried_stack = TP_POOL_STACK_INFORMATION::default();
        assert_ne!(QueryThreadpoolStackInformation(pool, &mut queried_stack), 0);
        assert_eq!(queried_stack.StackReserve, requested_stack.StackReserve);
        assert_eq!(queried_stack.StackCommit, requested_stack.StackCommit);

        let cleanup_group = CreateThreadpoolCleanupGroup();
        assert_ne!(cleanup_group, 0);
        CloseThreadpoolCleanupGroupMembers(cleanup_group, 0, ptr::null_mut());
        CloseThreadpoolCleanupGroup(cleanup_group);
        CloseThreadpool(pool);
    }
}
