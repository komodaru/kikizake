#![cfg(windows)]

use std::ffi::CString;
use std::mem::size_of;
use std::ptr;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_IO_COMPLETION, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Kernel::{SLIST_ENTRY, SLIST_HEADER};
use windows_sys::Win32::System::Threading::*;

fn ansi_name(label: &str) -> CString {
    CString::new(format!("kikizake-sync-{label}-{}", std::process::id())).unwrap()
}

fn wide_name(label: &str) -> Vec<u16> {
    format!("kikizake-sync-{label}-{}", std::process::id())
        .encode_utf16()
        .chain(Some(0))
        .collect()
}

unsafe fn close_handle(handle: HANDLE) {
    assert!(!handle.is_null());
    assert_ne!(unsafe { CloseHandle(handle) }, 0);
}

fn wait_until(count: &AtomicUsize, expected: usize) {
    for _ in 0..5_000 {
        if count.load(Ordering::SeqCst) >= expected {
            return;
        }
        unsafe { Sleep(1) };
    }
    panic!("callback count did not reach {expected}");
}

unsafe extern "system" fn wait_or_timer_callback(
    context: *mut core::ffi::c_void,
    _timer_or_wait_fired: bool,
) {
    if !context.is_null() {
        unsafe { &*(context as *const AtomicUsize) }.fetch_add(1, Ordering::SeqCst);
    }
}

unsafe extern "system" fn work_item_callback(context: *mut core::ffi::c_void) -> u32 {
    if !context.is_null() {
        unsafe { &*(context as *const AtomicUsize) }.fetch_add(1, Ordering::SeqCst);
    }
    0
}

unsafe extern "system" fn apc_callback(parameter: usize) {
    unsafe { &*(parameter as *const AtomicUsize) }.fetch_add(1, Ordering::SeqCst);
}

unsafe extern "system" fn init_once_callback(
    _init_once: *mut INIT_ONCE,
    parameter: *mut core::ffi::c_void,
    context: *mut *mut core::ffi::c_void,
) -> windows_sys::core::BOOL {
    unsafe {
        (*(parameter as *mut u32)) += 1;
        *context = 40usize as *mut core::ffi::c_void;
    }
    1
}

struct CriticalConditionState {
    cs: CRITICAL_SECTION,
    cv: CONDITION_VARIABLE,
    ready: i32,
}

struct SrwConditionState {
    lock: SRWLOCK,
    cv: CONDITION_VARIABLE,
    ready: i32,
}

#[repr(align(16))]
struct AlignedSList(SLIST_HEADER);

#[test]
fn critical_sections_srw_locks_condition_variables_init_once_and_slists_execute() {
    unsafe {
        let mut cs = CRITICAL_SECTION::default();
        InitializeCriticalSection(&mut cs);
        assert_ne!(TryEnterCriticalSection(&mut cs), 0);
        LeaveCriticalSection(&mut cs);
        EnterCriticalSection(&mut cs);
        LeaveCriticalSection(&mut cs);
        DeleteCriticalSection(&mut cs);

        let mut spun = CRITICAL_SECTION::default();
        assert_ne!(InitializeCriticalSectionAndSpinCount(&mut spun, 16), 0);
        let _previous_spin = SetCriticalSectionSpinCount(&mut spun, 32);
        DeleteCriticalSection(&mut spun);

        let mut extended = CRITICAL_SECTION::default();
        assert_ne!(InitializeCriticalSectionEx(&mut extended, 32, 0), 0);
        EnterCriticalSection(&mut extended);
        LeaveCriticalSection(&mut extended);
        DeleteCriticalSection(&mut extended);

        let mut lock = SRWLOCK::default();
        InitializeSRWLock(&mut lock);
        assert!(TryAcquireSRWLockExclusive(&mut lock));
        ReleaseSRWLockExclusive(&mut lock);
        AcquireSRWLockExclusive(&mut lock);
        ReleaseSRWLockExclusive(&mut lock);
        assert!(TryAcquireSRWLockShared(&mut lock));
        ReleaseSRWLockShared(&mut lock);
        AcquireSRWLockShared(&mut lock);
        ReleaseSRWLockShared(&mut lock);
    }

    let critical_state = Box::leak(Box::new(CriticalConditionState {
        cs: CRITICAL_SECTION::default(),
        cv: CONDITION_VARIABLE::default(),
        ready: 0,
    }));
    let critical_addr = critical_state as *mut CriticalConditionState as usize;
    unsafe {
        let shared = critical_addr as *mut CriticalConditionState;
        InitializeCriticalSection(&mut (*shared).cs);
        InitializeConditionVariable(&mut (*shared).cv);
    }
    let critical_thread = std::thread::spawn(move || unsafe {
        let shared = critical_addr as *mut CriticalConditionState;
        EnterCriticalSection(&mut (*shared).cs);
        (*shared).ready = 1;
        WakeConditionVariable(&mut (*shared).cv);
        LeaveCriticalSection(&mut (*shared).cs);
    });
    unsafe {
        let shared = critical_addr as *mut CriticalConditionState;
        EnterCriticalSection(&mut (*shared).cs);
        while (*shared).ready == 0 {
            assert_ne!(
                SleepConditionVariableCS(&mut (*shared).cv, &mut (*shared).cs, 1_000),
                0
            );
        }
        WakeAllConditionVariable(&mut (*shared).cv);
        LeaveCriticalSection(&mut (*shared).cs);
    }
    critical_thread.join().unwrap();
    unsafe {
        let shared = critical_addr as *mut CriticalConditionState;
        DeleteCriticalSection(&mut (*shared).cs);
        drop(Box::from_raw(shared));
    }

    let srw_state = Box::leak(Box::new(SrwConditionState {
        lock: SRWLOCK::default(),
        cv: CONDITION_VARIABLE::default(),
        ready: 0,
    }));
    let srw_addr = srw_state as *mut SrwConditionState as usize;
    unsafe {
        let shared = srw_addr as *mut SrwConditionState;
        InitializeSRWLock(&mut (*shared).lock);
        InitializeConditionVariable(&mut (*shared).cv);
    }
    let srw_thread = std::thread::spawn(move || unsafe {
        let shared = srw_addr as *mut SrwConditionState;
        AcquireSRWLockExclusive(&mut (*shared).lock);
        (*shared).ready = 1;
        WakeConditionVariable(&mut (*shared).cv);
        ReleaseSRWLockExclusive(&mut (*shared).lock);
    });
    unsafe {
        let shared = srw_addr as *mut SrwConditionState;
        AcquireSRWLockExclusive(&mut (*shared).lock);
        while (*shared).ready == 0 {
            assert_ne!(
                SleepConditionVariableSRW(&mut (*shared).cv, &mut (*shared).lock, 1_000, 0),
                0
            );
        }
        ReleaseSRWLockExclusive(&mut (*shared).lock);
    }
    srw_thread.join().unwrap();
    unsafe {
        drop(Box::from_raw(srw_addr as *mut SrwConditionState));
    }

    unsafe {
        let mut once = INIT_ONCE::default();
        InitOnceInitialize(&mut once);
        let mut pending = 0;
        let mut context = ptr::null_mut();
        assert_ne!(
            InitOnceBeginInitialize(&mut once, 0, &mut pending, &mut context),
            0
        );
        assert_ne!(pending, 0);
        assert_ne!(
            InitOnceComplete(&mut once, 0, 8usize as *const core::ffi::c_void),
            0
        );

        let mut execute_once = INIT_ONCE::default();
        InitOnceInitialize(&mut execute_once);
        let mut callback_count = 0u32;
        let mut callback_context = ptr::null_mut();
        assert_ne!(
            InitOnceExecuteOnce(
                &mut execute_once,
                Some(init_once_callback),
                &raw mut callback_count as *mut core::ffi::c_void,
                &mut callback_context,
            ),
            0
        );
        assert_eq!(callback_count, 1);
        assert_eq!(callback_context as usize, 40);

        let mut list = AlignedSList(SLIST_HEADER::default());
        InitializeSListHead(&mut list.0);
        let mut first = SLIST_ENTRY::default();
        assert!(InterlockedPushEntrySList(&mut list.0, &mut first).is_null());
        assert_eq!(QueryDepthSList(&list.0), 1);
        assert_eq!(InterlockedPopEntrySList(&mut list.0), &raw mut first);
        assert_eq!(QueryDepthSList(&list.0), 0);

        let mut chain = [
            SLIST_ENTRY::default(),
            SLIST_ENTRY::default(),
            SLIST_ENTRY::default(),
        ];
        chain[0].Next = &raw mut chain[1];
        chain[1].Next = &raw mut chain[2];
        assert!(InterlockedPushListSListEx(&mut list.0, &mut chain[0], &mut chain[2], 3).is_null());
        assert_eq!(QueryDepthSList(&list.0), 3);
        assert!(!InterlockedFlushSList(&mut list.0).is_null());
        assert_eq!(QueryDepthSList(&list.0), 0);
    }
}

#[test]
fn events_mutexes_semaphores_and_wait_functions_execute() {
    unsafe {
        let event_a_name = ansi_name("event-a");
        let event_a = CreateEventA(ptr::null(), 1, 0, event_a_name.as_ptr() as *const u8);
        assert!(!event_a.is_null());
        let opened_event_a = OpenEventA(EVENT_ALL_ACCESS, 0, event_a_name.as_ptr() as *const u8);
        close_handle(opened_event_a);

        let event_w_name = wide_name("event-w");
        let event_w = CreateEventW(ptr::null(), 1, 0, event_w_name.as_ptr());
        assert!(!event_w.is_null());
        let opened_event_w = OpenEventW(EVENT_ALL_ACCESS, 0, event_w_name.as_ptr());
        close_handle(opened_event_w);

        let event_ex_a = CreateEventExA(ptr::null(), ptr::null(), 0, EVENT_ALL_ACCESS);
        close_handle(event_ex_a);
        let event_ex_w = CreateEventExW(ptr::null(), ptr::null(), 0, EVENT_ALL_ACCESS);
        close_handle(event_ex_w);

        assert_ne!(SetEvent(event_a), 0);
        assert_eq!(WaitForSingleObject(event_a, 0), WAIT_OBJECT_0);
        assert_ne!(ResetEvent(event_a), 0);
        assert_ne!(PulseEvent(event_a), 0);
        assert_ne!(SetEvent(event_w), 0);
        assert_eq!(WaitForSingleObjectEx(event_w, 0, 1), WAIT_OBJECT_0);
        close_handle(event_a);
        close_handle(event_w);

        let mutex_a = CreateMutexA(ptr::null(), 1, ptr::null());
        assert!(!mutex_a.is_null());
        assert_ne!(ReleaseMutex(mutex_a), 0);
        close_handle(mutex_a);

        let mutex_w_name = wide_name("mutex-w");
        let mutex_w = CreateMutexW(ptr::null(), 0, mutex_w_name.as_ptr());
        assert!(!mutex_w.is_null());
        let opened_mutex_w = OpenMutexW(MUTEX_ALL_ACCESS, 0, mutex_w_name.as_ptr());
        assert!(!opened_mutex_w.is_null());
        assert_eq!(WaitForSingleObject(opened_mutex_w, 0), WAIT_OBJECT_0);
        assert_ne!(ReleaseMutex(opened_mutex_w), 0);
        close_handle(opened_mutex_w);
        close_handle(mutex_w);
        close_handle(CreateMutexExA(
            ptr::null(),
            ptr::null(),
            0,
            MUTEX_ALL_ACCESS,
        ));
        close_handle(CreateMutexExW(
            ptr::null(),
            ptr::null(),
            0,
            MUTEX_ALL_ACCESS,
        ));

        let semaphore_a = CreateSemaphoreA(ptr::null(), 1, 2, ptr::null());
        assert!(!semaphore_a.is_null());
        assert_eq!(WaitForSingleObject(semaphore_a, 0), WAIT_OBJECT_0);
        let mut previous_count = -1;
        assert_ne!(ReleaseSemaphore(semaphore_a, 1, &mut previous_count), 0);
        assert_eq!(previous_count, 0);
        close_handle(semaphore_a);

        let semaphore_w_name = wide_name("semaphore-w");
        let semaphore_w = CreateSemaphoreW(ptr::null(), 1, 2, semaphore_w_name.as_ptr());
        assert!(!semaphore_w.is_null());
        let opened_semaphore_w = OpenSemaphoreW(SEMAPHORE_ALL_ACCESS, 0, semaphore_w_name.as_ptr());
        close_handle(opened_semaphore_w);
        close_handle(semaphore_w);
        close_handle(CreateSemaphoreExA(
            ptr::null(),
            1,
            2,
            ptr::null(),
            0,
            SEMAPHORE_ALL_ACCESS,
        ));
        close_handle(CreateSemaphoreExW(
            ptr::null(),
            1,
            2,
            ptr::null(),
            0,
            SEMAPHORE_ALL_ACCESS,
        ));

        let auto_event = CreateEventW(ptr::null(), 0, 0, ptr::null());
        assert!(!auto_event.is_null());
        assert_ne!(SetEvent(auto_event), 0);
        assert_eq!(WaitForSingleObject(auto_event, 0), WAIT_OBJECT_0);
        assert_ne!(SetEvent(auto_event), 0);
        let handles = [auto_event];
        assert_eq!(
            WaitForMultipleObjects(1, handles.as_ptr(), 0, 0),
            WAIT_OBJECT_0
        );
        assert_ne!(SetEvent(auto_event), 0);
        assert_eq!(WaitForSingleObjectEx(auto_event, 0, 1), WAIT_OBJECT_0);
        assert_ne!(SetEvent(auto_event), 0);
        assert_eq!(
            WaitForMultipleObjectsEx(1, handles.as_ptr(), 0, 0, 1),
            WAIT_OBJECT_0
        );

        let signal_event = CreateEventW(ptr::null(), 1, 0, ptr::null());
        let wait_event = CreateEventW(ptr::null(), 1, 1, ptr::null());
        assert!(!signal_event.is_null());
        assert!(!wait_event.is_null());
        assert_eq!(
            SignalObjectAndWait(signal_event, wait_event, 0, 0),
            WAIT_OBJECT_0
        );
        assert_eq!(WaitForSingleObject(signal_event, 0), WAIT_OBJECT_0);
        close_handle(signal_event);
        close_handle(wait_event);
        close_handle(auto_event);
    }
}

#[test]
fn waitable_timers_execute() {
    unsafe {
        let timer_a_name = ansi_name("timer-a");
        let timer_a = CreateWaitableTimerA(ptr::null(), 0, timer_a_name.as_ptr() as *const u8);
        assert!(!timer_a.is_null());
        let opened_timer_a =
            OpenWaitableTimerA(TIMER_ALL_ACCESS, 0, timer_a_name.as_ptr() as *const u8);
        close_handle(opened_timer_a);

        let timer_w_name = wide_name("timer-w");
        let timer_w = CreateWaitableTimerW(ptr::null(), 0, timer_w_name.as_ptr());
        assert!(!timer_w.is_null());
        let opened_timer_w = OpenWaitableTimerW(TIMER_ALL_ACCESS, 0, timer_w_name.as_ptr());
        close_handle(opened_timer_w);

        close_handle(CreateWaitableTimerExA(
            ptr::null(),
            ptr::null(),
            0,
            TIMER_ALL_ACCESS,
        ));
        close_handle(CreateWaitableTimerExW(
            ptr::null(),
            ptr::null(),
            0,
            TIMER_ALL_ACCESS,
        ));

        let due_time = -10_000i64;
        assert_ne!(
            SetWaitableTimer(timer_a, &due_time, 0, None, ptr::null(), 0),
            0
        );
        assert_eq!(WaitForSingleObject(timer_a, 1_000), WAIT_OBJECT_0);
        assert_ne!(CancelWaitableTimer(timer_a), 0);
        assert_ne!(
            SetWaitableTimerEx(timer_a, &due_time, 0, None, ptr::null(), ptr::null(), 0),
            0
        );
        assert_eq!(WaitForSingleObject(timer_a, 1_000), WAIT_OBJECT_0);
        assert_ne!(CancelWaitableTimer(timer_a), 0);

        close_handle(timer_a);
        close_handle(timer_w);
    }
}

#[test]
fn timer_queues_execute_and_clean_up_callbacks() {
    unsafe {
        let queue = CreateTimerQueue();
        assert!(!queue.is_null());
        let fired = AtomicUsize::new(0);
        let context = &raw const fired as *const AtomicUsize as *const core::ffi::c_void;

        let mut timer = ptr::null_mut();
        assert_ne!(
            CreateTimerQueueTimer(
                &mut timer,
                queue,
                Some(wait_or_timer_callback),
                context,
                1_000,
                0,
                WT_EXECUTEONLYONCE
            ),
            0
        );
        assert!(!timer.is_null());
        assert_ne!(ChangeTimerQueueTimer(queue, timer, 10, 0), 0);
        wait_until(&fired, 1);

        let mut canceled_timer = ptr::null_mut();
        assert_ne!(
            CreateTimerQueueTimer(
                &mut canceled_timer,
                queue,
                Some(wait_or_timer_callback),
                context,
                60_000,
                0,
                WT_EXECUTEDEFAULT
            ),
            0
        );
        assert_ne!(CancelTimerQueueTimer(queue, canceled_timer), 0);

        let mut deleted_timer = ptr::null_mut();
        assert_ne!(
            CreateTimerQueueTimer(
                &mut deleted_timer,
                queue,
                Some(wait_or_timer_callback),
                context,
                60_000,
                0,
                WT_EXECUTEDEFAULT
            ),
            0
        );
        assert_ne!(
            DeleteTimerQueueTimer(queue, deleted_timer, ptr::null_mut()),
            0
        );

        let legacy_timer =
            SetTimerQueueTimer(queue, Some(wait_or_timer_callback), context, 10, 0, 0);
        assert!(!legacy_timer.is_null());
        wait_until(&fired, 2);
        assert_ne!(
            DeleteTimerQueueTimer(queue, legacy_timer, ptr::null_mut()),
            0
        );

        assert_ne!(DeleteTimerQueueEx(queue, INVALID_HANDLE_VALUE), 0);

        let empty_queue = CreateTimerQueue();
        assert!(!empty_queue.is_null());
        assert_ne!(DeleteTimerQueue(empty_queue), 0);
    }
}

#[test]
fn address_waits_apcs_work_items_and_registered_waits_execute() {
    let value = Arc::new(AtomicU32::new(0));
    let address = Arc::as_ptr(&value) as *const core::ffi::c_void;
    let writer_value = Arc::clone(&value);
    let address_bits = address as usize;
    let writer = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(20));
        writer_value.store(1, Ordering::SeqCst);
        unsafe { WakeByAddressSingle(address_bits as *const core::ffi::c_void) };
    });
    let zero = 0u32;
    unsafe {
        assert_ne!(
            WaitOnAddress(
                address,
                &raw const zero as *const u32 as *const core::ffi::c_void,
                size_of::<u32>(),
                1_000,
            ),
            0
        );
        WakeByAddressAll(address);
    }
    writer.join().unwrap();
    assert_eq!(value.load(Ordering::SeqCst), 1);

    unsafe {
        let apc_count = AtomicUsize::new(0);
        let apc_context = &raw const apc_count as usize;
        assert_ne!(
            QueueUserAPC(Some(apc_callback), GetCurrentThread(), apc_context),
            0
        );
        assert_ne!(
            QueueUserAPC2(
                Some(apc_callback),
                GetCurrentThread(),
                apc_context,
                QUEUE_USER_APC_FLAGS_NONE
            ),
            0
        );
        let mut alertable_result = WAIT_IO_COMPLETION;
        for _ in 0..100 {
            if apc_count.load(Ordering::SeqCst) >= 2 {
                break;
            }
            alertable_result = SleepEx(10, 1);
        }
        assert_eq!(alertable_result, WAIT_IO_COMPLETION);
        assert!(apc_count.load(Ordering::SeqCst) >= 2);

        let work_count = AtomicUsize::new(0);
        let work_context = &raw const work_count as *const AtomicUsize as *const core::ffi::c_void;
        assert_ne!(
            QueueUserWorkItem(Some(work_item_callback), work_context, WT_EXECUTEDEFAULT),
            0
        );
        wait_until(&work_count, 1);

        let wait_count = AtomicUsize::new(0);
        let wait_context = &raw const wait_count as *const AtomicUsize as *const core::ffi::c_void;
        let event = CreateEventW(ptr::null(), 1, 0, ptr::null());
        assert!(!event.is_null());
        let mut canceled_wait = ptr::null_mut();
        assert_ne!(
            RegisterWaitForSingleObject(
                &mut canceled_wait,
                event,
                Some(wait_or_timer_callback),
                wait_context,
                INFINITE,
                WT_EXECUTEONLYONCE,
            ),
            0
        );
        assert_ne!(UnregisterWait(canceled_wait), 0);

        let mut completed_wait = ptr::null_mut();
        assert_ne!(
            RegisterWaitForSingleObject(
                &mut completed_wait,
                event,
                Some(wait_or_timer_callback),
                wait_context,
                INFINITE,
                WT_EXECUTEONLYONCE,
            ),
            0
        );
        assert_ne!(SetEvent(event), 0);
        wait_until(&wait_count, 1);
        assert_ne!(UnregisterWaitEx(completed_wait, INVALID_HANDLE_VALUE), 0);
        close_handle(event);

        Sleep(0);
        assert_eq!(SleepEx(0, 0), 0);
        let _yielded = SwitchToThread();
    }
}
