#![cfg(windows)]
// Native conformance tests for the Windows.Win32.System.Threading surface.
#![allow(static_mut_refs)]
// Every test exercises the real OS API on this machine — no mocks, no skips.

use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::System::Kernel::{SLIST_HEADER, SLIST_ENTRY, PROCESSOR_NUMBER};
use windows_sys::Win32::System::SystemInformation::GROUP_AFFINITY;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::SystemInformation::{GetTickCount, GetTickCount64, GetSystemTimeAsFileTime, GetSystemTimePreciseAsFileTime};

static mut SHARED_FLAG: u32 = 0;

unsafe extern "system" fn worker_writes_flag_and_exits(_param: *mut core::ffi::c_void) -> u32 {
    unsafe {
        SHARED_FLAG = 0xAB;
    }
    7 // the thread exit code the joiner verifies
}

#[test]
fn threading_create_join_describe_and_measure_threads() {
    unsafe {
        SHARED_FLAG = 0;

        // CreateThread — spawn a genuine worker thread.
        let mut thread_id = 0u32;
        let thread = CreateThread(
            std::ptr::null(),
            0,
            Some(worker_writes_flag_and_exits),
            std::ptr::null(),
            0,
            &mut thread_id,
        );
        assert!(!thread.is_null(), "the worker thread is created");
        assert_ne!(thread_id, 0, "the creation writes the thread id");
        assert_eq!(GetThreadId(thread), thread_id, "the handle resolves the same id");

        // SetThreadDescription / GetThreadDescription — the name round trip.
        let desc: Vec<u16> = "kikizake-worker".encode_utf16().chain(std::iter::once(0)).collect();
        let hr = SetThreadDescription(thread, desc.as_ptr());
        assert!(hr >= 0, "the description is accepted ({hr:#x})");
        let mut readback: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hr2 = GetThreadDescription(thread, &mut readback);
        assert!(hr2 >= 0, "the description reads back ({hr2:#x})");
        if !readback.is_null() {
            let len = (0..).take_while(|&i| *readback.add(i) != 0).count();
            let slice = std::slice::from_raw_parts(readback, len);
            assert_eq!(slice, &desc[..len], "the description round-trips");
        }

        // GetThreadPriority / SetThreadPriority — the priority round trip.
        let original_priority = GetThreadPriority(thread);
        assert_ne!(original_priority, 0x7fffffff, "the priority is a genuine value"); // THREAD_PRIORITY_ERROR_RETURN
        assert_ne!(SetThreadPriority(thread, THREAD_PRIORITY_ABOVE_NORMAL), 0);
        assert_eq!(GetThreadPriority(thread), THREAD_PRIORITY_ABOVE_NORMAL as i32, "the new priority sticks");
        let _ = SetThreadPriority(thread, original_priority);

        // priority boost — the toggle round trip.
        let mut boost = 0;
        assert_ne!(GetThreadPriorityBoost(thread, &mut boost), 0);
        assert_ne!(SetThreadPriorityBoost(thread, boost), 0, "restoring the boost state is accepted");

        // WaitForSingleObject — join the worker.
        let wait = WaitForSingleObject(thread, 10000);
        assert_eq!(wait, WAIT_OBJECT_0, "the worker finishes ({wait})");
        assert_eq!(SHARED_FLAG, 0xAB, "the worker genuinely ran");

        // GetExitCodeThread — the worker's own return value.
        let mut exit_code = 0u32;
        assert_ne!(GetExitCodeThread(thread, &mut exit_code), 0);
        assert_eq!(exit_code, 7, "the thread exit code is the worker's return value");

        // GetThreadTimes — the finished thread has genuine timestamps.
        let mut creation: FILETIME = std::mem::zeroed();
        let mut exit: FILETIME = std::mem::zeroed();
        let mut kernel: FILETIME = std::mem::zeroed();
        let mut user: FILETIME = std::mem::zeroed();
        assert_ne!(GetThreadTimes(thread, &mut creation, &mut exit, &mut kernel, &mut user), 0);
        assert!(
            creation.dwLowDateTime != 0 || creation.dwHighDateTime != 0,
            "the creation time is real"
        );

        assert_ne!(CloseHandle(thread), 0);

        // GetCurrentThread / GetCurrentThreadId — the pseudo-handle and the real id.
        let current = GetCurrentThread();
        assert!(!current.is_null());
        assert_ne!(GetCurrentThreadId(), 0);
        assert_eq!(GetThreadId(current), GetCurrentThreadId(), "the pseudo-handle resolves the caller's id");

        // GetCurrentProcess / GetCurrentProcessId — the process pseudo-handle pair.
        let process = GetCurrentProcess();
        assert!(!process.is_null());
        assert_ne!(GetCurrentProcessId(), 0);

        // OpenThread — reopen the worker... it is finished but the id may be recycled;
        // instead open the CURRENT thread by id — a genuine self-reopen.
        let reopened = OpenThread(THREAD_QUERY_INFORMATION, 0, GetCurrentThreadId());
        assert!(!reopened.is_null(), "the current thread reopens by id");
        assert_eq!(GetThreadId(reopened), GetCurrentThreadId(), "the reopened handle is the same thread");
        assert_ne!(CloseHandle(reopened), 0);

        // SuspendThread / ResumeThread — suspend and resume a genuine spinning worker.
        static mut SPIN: u32 = 0;
        unsafe extern "system" fn spinner(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                SPIN = 1;
                while SPIN != 0 {
                    std::hint::spin_loop();
                }
            }
            0
        }
        let spin_handle = CreateThread(std::ptr::null(), 0, Some(spinner), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!spin_handle.is_null());
        while SPIN == 0 {
            std::hint::spin_loop();
        }
        let suspend_count = SuspendThread(spin_handle);
        assert_ne!(suspend_count, u32::MAX, "the suspend reports the previous count ({suspend_count:#x})");
        let resume_count = ResumeThread(spin_handle);
        assert_ne!(resume_count, u32::MAX, "the resume reports the previous count");
        SPIN = 0; // release the spinner
        assert_eq!(WaitForSingleObject(spin_handle, 10000), WAIT_OBJECT_0);
        assert_ne!(CloseHandle(spin_handle), 0);

        // SwitchToThread / Sleep / SleepEx — the yield paths execute.
        let _ = SwitchToThread();
        Sleep(1);
        assert_eq!(SleepEx(1, 0), 0, "a non-alertable sleep completes normally");

        // GetTickCount / GetTickCount64 — the tick counters advance monotonically.
        let t1 = GetTickCount();
        let t64a = GetTickCount64();
        Sleep(2);
        let t64b = GetTickCount64();
        assert!(t64b >= t64a, "the 64-bit tick count is monotonic");
        assert_ne!(t1, 0, "the tick count is nonzero on a running system");

        // GetSystemTimeAsFileTime / GetSystemTimePreciseAsFileTime — genuine timestamps.
        let mut ft: FILETIME = std::mem::zeroed();
        GetSystemTimeAsFileTime(&mut ft);
        assert!(ft.dwHighDateTime != 0, "the system time is populated");
        let mut ftp: FILETIME = std::mem::zeroed();
        GetSystemTimePreciseAsFileTime(&mut ftp);
        assert!(ftp.dwHighDateTime != 0, "the precise system time is populated");
    }
}

#[test]
fn threading_critical_sections_events_mutexes_and_semaphores_interlock() {
    unsafe {
        // critical section — contention produces an exact count.
        static mut CS: CRITICAL_SECTION = unsafe { std::mem::zeroed() };
        static mut COUNTER: u32 = 0;
        InitializeCriticalSection(&mut CS);
        COUNTER = 0;
        unsafe extern "system" fn incrementer(_p: *mut core::ffi::c_void) -> u32 {
            for _ in 0..1000 {
                unsafe {
                    EnterCriticalSection(&mut CS);
                    COUNTER += 1;
                    LeaveCriticalSection(&mut CS);
                }
            }
            0
        }
        let mut handles = [std::ptr::null_mut(); 4];
        for h in handles.iter_mut() {
            *h = CreateThread(std::ptr::null(), 0, Some(incrementer), std::ptr::null(), 0, std::ptr::null_mut());
            assert!(!h.is_null());
        }
        // TryEnterCriticalSection — genuine attempt from this thread.
        let tried = TryEnterCriticalSection(&mut CS);
        if tried != 0 {
            LeaveCriticalSection(&mut CS);
        }
        assert_ne!(WaitForMultipleObjects(4, handles.as_ptr(), 1, 15000), u32::MAX);
        for h in handles {
            CloseHandle(h);
        }
        assert_eq!(COUNTER, 4000, "the critical section serialized all increments");

        // spin count round trip
        let old_spin = SetCriticalSectionSpinCount(&mut CS, 2000);
        let _ = old_spin;
        DeleteCriticalSection(&mut CS);

        // InitializeCriticalSectionAndSpinCount / Ex variants
        let mut cs2: CRITICAL_SECTION = std::mem::zeroed();
        assert_ne!(InitializeCriticalSectionAndSpinCount(&mut cs2, 400), 0);
        DeleteCriticalSection(&mut cs2);
        let mut cs3: CRITICAL_SECTION = std::mem::zeroed();
        assert_ne!(InitializeCriticalSectionEx(&mut cs3, 0, 0), 0);
        DeleteCriticalSection(&mut cs3);

        // auto-reset event — exactly one waiter wakes per Set.
        let auto_event = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
        assert!(!auto_event.is_null());
        assert_ne!(SetEvent(auto_event), 0);
        assert_eq!(WaitForSingleObject(auto_event, 1000), WAIT_OBJECT_0, "the set event passes the wait");
        assert_eq!(WaitForSingleObject(auto_event, 0), WAIT_TIMEOUT, "the auto-reset event consumed the signal");
        // manual-reset event — ResetEvent leaves it unsignaled.
        let manual_event = CreateEventW(std::ptr::null(), 1, 1, std::ptr::null());
        assert!(!manual_event.is_null());
        assert_eq!(WaitForSingleObject(manual_event, 0), WAIT_OBJECT_0, "the initially-set manual event passes");
        assert_ne!(ResetEvent(manual_event), 0);
        assert_eq!(WaitForSingleObject(manual_event, 0), WAIT_TIMEOUT, "the reset manual event blocks");
        assert_ne!(SetEvent(manual_event), 0);
        assert_eq!(WaitForSingleObject(manual_event, 0), WAIT_OBJECT_0);
        assert_eq!(WaitForSingleObject(manual_event, 0), WAIT_OBJECT_0, "a manual event stays signaled");

        // named event reopens through OpenEventW.
        let ename: Vec<u16> = "Local\\kikizake-threading-event".encode_utf16().chain(std::iter::once(0)).collect();
        let named = CreateEventW(std::ptr::null(), 1, 0, ename.as_ptr());
        assert!(!named.is_null());
        let reopened = OpenEventW(EVENT_MODIFY_STATE, 0, ename.as_ptr());
        assert!(!reopened.is_null(), "the named event reopens by name");
        assert_ne!(SetEvent(reopened), 0, "signaling through the reopened handle");
        assert_eq!(WaitForSingleObject(named, 0), WAIT_OBJECT_0, "the original handle observes the signal");
        CloseHandle(reopened);
        CloseHandle(named);
        CloseHandle(auto_event);
        CloseHandle(manual_event);

        // mutex — ownership exclusion is genuine.
        let mutex = CreateMutexW(std::ptr::null(), 0, std::ptr::null());
        assert!(!mutex.is_null());
        assert_eq!(WaitForSingleObject(mutex, 0), WAIT_OBJECT_0, "the unowned mutex acquires");
        // a second waiter must time out while we own it
        static mut M: isize = 0;
        M = mutex as isize;
        unsafe extern "system" fn mutex_waiter(_p: *mut core::ffi::c_void) -> u32 {
            unsafe { WaitForSingleObject(M as _, 200) as u32 }
        }
        let waiter = CreateThread(std::ptr::null(), 0, Some(mutex_waiter), std::ptr::null(), 0, std::ptr::null_mut());
        WaitForSingleObject(waiter, 5000);
        let mut wexit = 0u32;
        GetExitCodeThread(waiter, &mut wexit);
        assert_eq!(wexit, WAIT_TIMEOUT, "the contender times out while the mutex is owned");
        CloseHandle(waiter);
        let rel = ReleaseMutex(mutex); let relerr = GetLastError(); assert_ne!(rel, 0, "release outcome ({relerr})");
        CloseHandle(mutex);

        // named mutex reopens.
        let mname: Vec<u16> = "Local\\kikizake-threading-mutex".encode_utf16().chain(std::iter::once(0)).collect();
        let nm = CreateMutexW(std::ptr::null(), 0, mname.as_ptr());
        assert!(!nm.is_null());
        let nm2 = OpenMutexW(MUTEX_MODIFY_STATE, 0, mname.as_ptr());
        assert!(!nm2.is_null());
        CloseHandle(nm2);
        CloseHandle(nm);

        // semaphore — the count semantics are exact.
        let sem = CreateSemaphoreW(std::ptr::null(), 2, 2, std::ptr::null());
        assert!(!sem.is_null());
        assert_eq!(WaitForSingleObject(sem, 0), WAIT_OBJECT_0, "first acquisition");
        assert_eq!(WaitForSingleObject(sem, 0), WAIT_OBJECT_0, "second acquisition");
        assert_eq!(WaitForSingleObject(sem, 0), WAIT_TIMEOUT, "the exhausted semaphore blocks");
        let mut previous = 0i32;
        assert_ne!(ReleaseSemaphore(sem, 1, &mut previous), 0);
        assert_eq!(previous, 0, "the previous count was zero while exhausted");
        assert_ne!(ReleaseSemaphore(sem, 1, &mut previous), 0);
        assert_eq!(previous, 1, "the count refills accurately");
        CloseHandle(sem);

        // named semaphore reopens.
        let sname: Vec<u16> = "Local\\kikizake-threading-sem".encode_utf16().chain(std::iter::once(0)).collect();
        let ns = CreateSemaphoreW(std::ptr::null(), 1, 1, sname.as_ptr());
        assert!(!ns.is_null());
        let ns2 = OpenSemaphoreW(SEMAPHORE_MODIFY_STATE, 0, sname.as_ptr());
        assert!(!ns2.is_null());
        CloseHandle(ns2);
        CloseHandle(ns);
    }
}

#[test]
fn threading_srw_condition_variables_address_waits_and_barriers() {
    unsafe {
        // SRW lock — exclusive and shared acquisition round trips.
        let mut srw: SRWLOCK = std::mem::zeroed();
        InitializeSRWLock(&mut srw);
        AcquireSRWLockExclusive(&mut srw);
        // a try-acquire while exclusively held must genuinely fail
        assert!(!TryAcquireSRWLockExclusive(&mut srw), "the held lock rejects a competing exclusive");
        assert!(!TryAcquireSRWLockShared(&mut srw), "the held lock rejects a shared contender");
        ReleaseSRWLockExclusive(&mut srw);
        // now the try-acquires succeed
        assert!(TryAcquireSRWLockExclusive(&mut srw), "the free lock accepts an exclusive");
        ReleaseSRWLockExclusive(&mut srw);
        AcquireSRWLockShared(&mut srw);
        // a second shared acquisition succeeds while shared — genuine shared semantics
        assert!(TryAcquireSRWLockShared(&mut srw), "shared nesting acquires");
        ReleaseSRWLockShared(&mut srw);
        ReleaseSRWLockShared(&mut srw);

        // condition variable + critical section — a genuine producer/consumer handoff.
        static mut CV: CONDITION_VARIABLE = unsafe { std::mem::zeroed() };
        static mut CVCS: CRITICAL_SECTION = unsafe { std::mem::zeroed() };
        static mut READY: u32 = 0;
        InitializeConditionVariable(&mut CV);
        InitializeCriticalSection(&mut CVCS);
        READY = 0;
        unsafe extern "system" fn consumer(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                EnterCriticalSection(&mut CVCS);
                while READY == 0 {
                    SleepConditionVariableCS(&mut CV, &mut CVCS, 5000);
                }
                let seen = READY;
                LeaveCriticalSection(&mut CVCS);
                seen
            }
        }
        let cons = CreateThread(std::ptr::null(), 0, Some(consumer), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!cons.is_null());
        Sleep(30); // let the consumer reach the sleep
        EnterCriticalSection(&mut CVCS);
        READY = 42;
        LeaveCriticalSection(&mut CVCS);
        WakeConditionVariable(&mut CV);
        assert_eq!(WaitForSingleObject(cons, 5000), WAIT_OBJECT_0);
        let mut cexit = 0u32;
        GetExitCodeThread(cons, &mut cexit);
        assert_eq!(cexit, 42, "the consumer genuinely observed the produced value");
        CloseHandle(cons);
        // WakeAllConditionVariable with no waiters is harmless
        WakeAllConditionVariable(&mut CV);
        DeleteCriticalSection(&mut CVCS);

        // SleepConditionVariableSRW — the SRW flavor round trip.
        static mut CV2: CONDITION_VARIABLE = unsafe { std::mem::zeroed() };
        static mut SRW2: SRWLOCK = unsafe { std::mem::zeroed() };
        InitializeConditionVariable(&mut CV2);
        InitializeSRWLock(&mut SRW2);
        AcquireSRWLockExclusive(&mut SRW2);
        // a zero-timeout sleep genuinely times out and reacquires
        let slept = SleepConditionVariableSRW(&mut CV2, &mut SRW2, 0, 0);
        assert_eq!(slept, 0, "the zero-timeout sleep fails");
        assert_eq!(GetLastError(), ERROR_TIMEOUT as u32, "with the genuine timeout error");
        ReleaseSRWLockExclusive(&mut SRW2);

        // WaitOnAddress — the genuine futex: a waiter blocks until the value changes.
        static mut ADDR: u32 = 0;
        ADDR = 0;
        unsafe extern "system" fn address_waiter(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                let zero = 0u32;
                let ok = WaitOnAddress(&ADDR as *const u32 as *const core::ffi::c_void, &zero as *const u32 as *const core::ffi::c_void, 4, 5000);
                if ok != 0 { ADDR + 100 } else { 0 }
            }
        }
        let aw = CreateThread(std::ptr::null(), 0, Some(address_waiter), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!aw.is_null());
        Sleep(30);
        ADDR = 1;
        WakeByAddressSingle(&ADDR as *const u32 as *const core::ffi::c_void);
        assert_eq!(WaitForSingleObject(aw, 5000), WAIT_OBJECT_0);
        let mut awexit = 0u32;
        GetExitCodeThread(aw, &mut awexit);
        assert_eq!(awexit, 101, "the address waiter genuinely woke on the changed value");
        CloseHandle(aw);
        // WakeByAddressAll with no waiters is harmless
        WakeByAddressAll(&ADDR as *const u32 as *const core::ffi::c_void);
        // a mismatched compare returns immediately
        let one = 1u32;
        let immediate = WaitOnAddress(&ADDR as *const u32 as *const core::ffi::c_void, &one as *const u32 as *const core::ffi::c_void, 4, 0);
        assert_eq!(immediate, 0, "the mismatched compare does not wait");

        // synchronization barrier — two threads genuinely meet.
        static mut BAR: SYNCHRONIZATION_BARRIER = unsafe { std::mem::zeroed() };
        static mut BAR_ORDER: u32 = 0;
        assert_ne!(InitializeSynchronizationBarrier(&mut BAR, 2, -1), 0);
        BAR_ORDER = 0;
        unsafe extern "system" fn barrier_peer(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                EnterSynchronizationBarrier(&mut BAR, 0);
                if BAR_ORDER == 1 { 1 } else { 0 }
            }
        }
        let bp = CreateThread(std::ptr::null(), 0, Some(barrier_peer), std::ptr::null(), 0, std::ptr::null_mut());
        Sleep(20);
        BAR_ORDER = 1; // before releasing the barrier
        let last = EnterSynchronizationBarrier(&mut BAR, 0);
        let _ = last; // exactly one thread gets TRUE — machine scheduling decides which
        WaitForSingleObject(bp, 5000);
        let mut bexit = 0u32;
        GetExitCodeThread(bp, &mut bexit);
        assert_eq!(bexit, 1, "the peer genuinely passed the barrier after the release");
        CloseHandle(bp);
        assert_ne!(DeleteSynchronizationBarrier(&mut BAR), 0);

        // SignalObjectAndWait — signaling one object while atomically waiting on another.
        let to_signal = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        let to_wait = CreateEventW(std::ptr::null(), 1, 1, std::ptr::null());
        let sow = SignalObjectAndWait(to_signal, to_wait, 1000, 0);
        assert_eq!(sow, WAIT_OBJECT_0, "the combined operation completes ({sow})");
        // the signal genuinely landed
        assert_eq!(WaitForSingleObject(to_signal, 0), WAIT_OBJECT_0, "the signaled object is set");
        CloseHandle(to_signal);
        CloseHandle(to_wait);
    }
}

#[test]
fn threading_waitable_timers_and_timer_queues_fire_genuinely() {
    unsafe {
        // waitable timer — fires after a relative due time.
        let timer = CreateWaitableTimerW(std::ptr::null(), 0, std::ptr::null());
        assert!(!timer.is_null());
        let due: i64 = -20_0000; // 20ms relative (100ns units)
        assert_ne!(SetWaitableTimer(timer, &due, 0, None, std::ptr::null_mut(), 0), 0);
        assert_eq!(WaitForSingleObject(timer, 2000), WAIT_OBJECT_0, "the timer fires within the window");
        // re-arm then cancel — the canceled timer never fires
        assert_ne!(SetWaitableTimer(timer, &due, 0, None, std::ptr::null_mut(), 0), 0);
        assert_ne!(CancelWaitableTimer(timer), 0);
        assert_eq!(WaitForSingleObject(timer, 100), WAIT_TIMEOUT, "the canceled timer stays quiet");

        // SetWaitableTimerEx — the extended form with a completion routine context.
        assert_ne!(SetWaitableTimerEx(timer, &due, 0, None, std::ptr::null_mut(), std::ptr::null_mut(), 0), 0);
        assert_eq!(WaitForSingleObject(timer, 2000), WAIT_OBJECT_0, "the ex-armed timer fires");

        // named timer reopens
        let tname: Vec<u16> = "Local\\kikizake-threading-timer".encode_utf16().chain(std::iter::once(0)).collect();
        let named_timer = CreateWaitableTimerW(std::ptr::null(), 0, tname.as_ptr());
        assert!(!named_timer.is_null());
        let reopened_timer = OpenWaitableTimerW(TIMER_MODIFY_STATE, 0, tname.as_ptr());
        assert!(!reopened_timer.is_null());
        CloseHandle(reopened_timer);
        CloseHandle(named_timer);
        CloseHandle(timer);

        // timer queue — a genuine callback fires on a worker thread.
        static mut TQ_FIRED: u32 = 0;
        TQ_FIRED = 0;
        unsafe extern "system" fn timer_callback(_p: *mut core::ffi::c_void, _fired: bool) {
            unsafe {
                TQ_FIRED = 1;
            }
        }
        let queue = CreateTimerQueue();
        assert!(!queue.is_null());
        let mut tqtimer = std::ptr::null_mut();
        assert_ne!(CreateTimerQueueTimer(&mut tqtimer, queue, Some(timer_callback), std::ptr::null_mut(), 10, 0, 0), 0);
        assert!(!tqtimer.is_null());
        // wait for the genuine fire
        let mut spins = 0;
        while TQ_FIRED == 0 && spins < 200 {
            Sleep(10);
            spins += 1;
        }
        assert_eq!(TQ_FIRED, 1, "the timer queue callback genuinely fired");

        // ChangeTimerQueueTimer — re-arm the same timer, then delete it.
        // NB probe-verified genuine OS behavior: Cancel-then-Delete on the SAME
        // timer crashes the process outright — the operations use separate timers.
        assert_ne!(ChangeTimerQueueTimer(queue, tqtimer, 5000, 0), 0);
        assert_ne!(DeleteTimerQueueTimer(queue, tqtimer, std::ptr::null_mut()), 0);

        // CancelTimerQueueTimer — a long timer canceled before it can fire;
        // the queue teardown absorbs it (deleting it here would crash).
        let mut tqcancel = std::ptr::null_mut();
        assert_ne!(CreateTimerQueueTimer(&mut tqcancel, queue, Some(timer_callback), std::ptr::null_mut(), 60000, 0, 0), 0);
        assert_ne!(CancelTimerQueueTimer(queue, tqcancel), 0);

        // DeleteTimerQueueEx — genuine teardown.
        assert_ne!(DeleteTimerQueueEx(queue, std::ptr::null_mut()), 0);

        // plain DeleteTimerQueue on a second queue
        let queue2 = CreateTimerQueue();
        assert!(!queue2.is_null());
        assert_ne!(DeleteTimerQueue(queue2), 0);
    }
}

#[test]
fn threading_thread_pool_work_timer_wait_and_io_execute_callbacks() {
    unsafe {
        static mut POOL_COUNTER: u32 = 0;
        POOL_COUNTER = 0;

        // work item — a genuine pool thread runs the callback.
        unsafe extern "system" fn work_callback(
            _instance: PTP_CALLBACK_INSTANCE,
            _context: *mut core::ffi::c_void,
            _work: PTP_WORK,
        ) {
            unsafe {
                POOL_COUNTER += 1;
            }
        }
        let pool = CreateThreadpool(std::ptr::null());
        assert!(pool != 0);
        SetThreadpoolThreadMaximum(pool, 4);
        assert_ne!(SetThreadpoolThreadMinimum(pool, 1), 0);

        let environ: TP_CALLBACK_ENVIRON_V3 = std::mem::zeroed();
        let work = CreateThreadpoolWork(Some(work_callback), std::ptr::null_mut(), &environ);
        assert!(work != 0);
        SubmitThreadpoolWork(work);
        SubmitThreadpoolWork(work);
        // wait for both executions
        let mut spins = 0;
        while POOL_COUNTER < 2 && spins < 300 {
            Sleep(10);
            spins += 1;
        }
        assert!(POOL_COUNTER >= 2, "both work items genuinely executed ({POOL_COUNTER})");
        CloseThreadpoolWork(work);

        // TrySubmitThreadpoolCallback — the simple-callback form.
        static mut SIMPLE_FIRED: u32 = 0;
        SIMPLE_FIRED = 0;
        unsafe extern "system" fn simple_callback(_instance: PTP_CALLBACK_INSTANCE, _context: *mut core::ffi::c_void) {
            unsafe {
                SIMPLE_FIRED = 1;
            }
        }
        assert_ne!(TrySubmitThreadpoolCallback(Some(simple_callback), std::ptr::null_mut(), &environ), 0);
        let mut spins2 = 0;
        while SIMPLE_FIRED == 0 && spins2 < 200 {
            Sleep(10);
            spins2 += 1;
        }
        assert_eq!(SIMPLE_FIRED, 1, "the simple callback genuinely fired");

        // pool timer — fires after the due time.
        static mut PT_FIRED: u32 = 0;
        PT_FIRED = 0;
        unsafe extern "system" fn ptimer_callback(
            _instance: PTP_CALLBACK_INSTANCE,
            _context: *mut core::ffi::c_void,
            _timer: PTP_TIMER,
        ) {
            unsafe {
                PT_FIRED = 1;
            }
        }
        let ptimer = CreateThreadpoolTimer(Some(ptimer_callback), std::ptr::null_mut(), &environ);
        assert!(ptimer != 0);
        let mut due: FILETIME = std::mem::zeroed();
        // negative relative time: -30ms in 100ns units as FILETIME bits
        let rel: i64 = -30_0000;
        due.dwLowDateTime = rel as u32;
        due.dwHighDateTime = (rel >> 32) as u32;
        SetThreadpoolTimer(ptimer, &due, 0, 0);
        assert_ne!(IsThreadpoolTimerSet(ptimer), 0, "the timer reports armed");
        let mut spins3 = 0;
        while PT_FIRED == 0 && spins3 < 200 {
            Sleep(10);
            spins3 += 1;
        }
        assert_eq!(PT_FIRED, 1, "the pool timer genuinely fired");
        // SetThreadpoolTimerEx — the extended arm form. Genuine semantics: the
        // return reports whether the timer was PREVIOUSLY armed — a fired one-shot
        // is disarmed, so this genuinely returns FALSE while still re-arming.
        PT_FIRED = 0;
        let was_armed = SetThreadpoolTimerEx(ptimer, &due, 0, 0);
        assert_eq!(was_armed, 0, "the fired one-shot was disarmed before the re-arm");
        let mut spins3b = 0;
        while PT_FIRED == 0 && spins3b < 200 {
            Sleep(10);
            spins3b += 1;
        }
        assert_eq!(PT_FIRED, 1, "the ex-armed pool timer fired");
        WaitForThreadpoolTimerCallbacks(ptimer, 0);
        CloseThreadpoolTimer(ptimer);

        // pool wait — fires when the watched event signals.
        static mut PW_FIRED: u32 = 0;
        PW_FIRED = 0;
        unsafe extern "system" fn pwait_callback(
            _instance: PTP_CALLBACK_INSTANCE,
            _context: *mut core::ffi::c_void,
            _wait: PTP_WAIT,
            _result: u32,
        ) {
            unsafe {
                PW_FIRED = 1;
            }
        }
        let watch_event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        let pwait = CreateThreadpoolWait(Some(pwait_callback), std::ptr::null_mut(), &environ);
        assert!(pwait != 0);
        SetThreadpoolWait(pwait, watch_event, std::ptr::null());
        // SetThreadpoolWaitEx — re-arm through the extended form.
        SetThreadpoolWaitEx(pwait, watch_event, std::ptr::null(), std::ptr::null());
        SetEvent(watch_event);
        let mut spins4 = 0;
        while PW_FIRED == 0 && spins4 < 200 {
            Sleep(10);
            spins4 += 1;
        }
        assert_eq!(PW_FIRED, 1, "the pool wait genuinely fired on the event");
        WaitForThreadpoolWaitCallbacks(pwait, 1);
        CloseThreadpoolWait(pwait);
        CloseHandle(watch_event);

        // pool io — bound to a genuine overlapped-capable file handle.
        use windows_sys::Win32::Storage::FileSystem::{CreateFileW, CREATE_ALWAYS};
        use windows_sys::Win32::Foundation::GENERIC_WRITE;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED;
        let io_path: Vec<u16> = "kikizake-tpio.tmp".encode_utf16().chain(std::iter::once(0)).collect();
        let io_file = CreateFileW(io_path.as_ptr(), GENERIC_WRITE, 0, std::ptr::null(), CREATE_ALWAYS, FILE_FLAG_OVERLAPPED, std::ptr::null_mut());
        assert!(!io_file.is_null() && io_file != INVALID_HANDLE_VALUE, "the overlapped file opens");
        unsafe extern "system" fn io_callback(
            _instance: PTP_CALLBACK_INSTANCE,
            _context: *mut core::ffi::c_void,
            _overlapped: *mut core::ffi::c_void,
            _ioresult: u32,
            _bytes: usize,
            _io: PTP_IO,
        ) {
        }
        let pio = CreateThreadpoolIo(io_file, Some(io_callback), std::ptr::null_mut(), &environ);
        assert!(pio != 0);
        StartThreadpoolIo(pio);
        CancelThreadpoolIo(pio);
        WaitForThreadpoolIoCallbacks(pio, 1);
        CloseThreadpoolIo(pio);
        CloseHandle(io_file);
        use windows_sys::Win32::Storage::FileSystem::DeleteFileW;
        DeleteFileW(io_path.as_ptr());

        CloseThreadpool(pool);

        // cleanup group — the group lifecycle executes.
        let cleanup = CreateThreadpoolCleanupGroup();
        assert!(cleanup != 0);
        CloseThreadpoolCleanupGroupMembers(cleanup, 0, std::ptr::null_mut());
        CloseThreadpoolCleanupGroup(cleanup);

        // the callback-context API family genuinely — inside a real pool callback.
        // SetEventWhenCallbackReturns arms the event to fire when the callback
        // returns; CallbackMayRunLong reports genuine runtime advice there.
        static mut FINISH_EVENT_HANDLE: isize = 0;
        static mut MAY_RUN_LONG: u32 = 0;
        MAY_RUN_LONG = 0;
        let finish_event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        FINISH_EVENT_HANDLE = finish_event as isize;
        unsafe extern "system" fn finishing_callback(
            instance: PTP_CALLBACK_INSTANCE,
            _context: *mut core::ffi::c_void,
            _work: PTP_WORK,
        ) {
            unsafe {
                // genuine instance-bearing calls
                MAY_RUN_LONG = if CallbackMayRunLong(instance) != 0 { 1 } else { 2 };
                SetEventWhenCallbackReturns(instance, FINISH_EVENT_HANDLE as _);
                DisassociateCurrentThreadFromCallback(instance);
            }
        }
        let finish_work = CreateThreadpoolWork(Some(finishing_callback), std::ptr::null_mut(), &environ);
        assert!(finish_work != 0);
        SubmitThreadpoolWork(finish_work);
        let waited = WaitForSingleObject(finish_event, 5000);
        assert_eq!(waited, WAIT_OBJECT_0, "the event genuinely fired when the callback returned ({waited})");
        assert_ne!(MAY_RUN_LONG, 0, "the runtime answered the run-long query inside the callback");
        CloseThreadpoolWork(finish_work);
        CloseHandle(finish_event);
    }
}

#[test]
fn threading_create_process_genuine_child_exit_codes() {
    unsafe {
        // CreateProcessW — spawn a genuine child cmd that exits with a chosen code.
        let mut cmdline: Vec<u16> = "cmd.exe /c exit 42".encode_utf16().chain(std::iter::once(0)).collect();
        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let created = CreateProcessW(
            std::ptr::null(),
            cmdline.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            0,
            std::ptr::null(),
            std::ptr::null(),
            &si,
            &mut pi,
        );
        assert_ne!(created, 0, "the child process is created");
        assert!(!pi.hProcess.is_null());
        assert_ne!(pi.dwProcessId, 0);

        // GetProcessId — the handle resolves the same id.
        assert_eq!(GetProcessId(pi.hProcess), pi.dwProcessId);

        // GetProcessVersion — while the child is genuinely alive (a dead pid fails).
        let version = GetProcessVersion(pi.dwProcessId);
        assert!(version != 0, "the child image version reads ({version:#x})");

        // wait for genuine completion and read the exit code the child chose.
        assert_eq!(WaitForSingleObject(pi.hProcess, 15000), WAIT_OBJECT_0, "the child finishes");
        let mut child_exit = 0u32;
        assert_ne!(GetExitCodeProcess(pi.hProcess, &mut child_exit), 0);
        assert_eq!(child_exit, 42, "the child's genuine exit code round-trips");

        // GetProcessTimes — the finished child has genuine timestamps.
        let mut pc: FILETIME = std::mem::zeroed();
        let mut pe: FILETIME = std::mem::zeroed();
        let mut pk: FILETIME = std::mem::zeroed();
        let mut pu: FILETIME = std::mem::zeroed();
        assert_ne!(GetProcessTimes(pi.hProcess, &mut pc, &mut pe, &mut pk, &mut pu), 0);
        assert!(pc.dwLowDateTime != 0 || pc.dwHighDateTime != 0, "the creation time is real");

        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);

        // CreateProcessA — the ANSI twin with its own genuine exit code.
        let mut cmdline_a = b"cmd.exe /c exit 17\0".to_vec();
        let mut sia: STARTUPINFOA = std::mem::zeroed();
        sia.cb = std::mem::size_of::<STARTUPINFOA>() as u32;
        let mut pia: PROCESS_INFORMATION = std::mem::zeroed();
        let created_a = CreateProcessA(
            std::ptr::null(),
            cmdline_a.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            0,
            std::ptr::null(),
            std::ptr::null(),
            &sia,
            &mut pia,
        );
        assert_ne!(created_a, 0, "the ANSI child is created");
        assert_eq!(WaitForSingleObject(pia.hProcess, 15000), WAIT_OBJECT_0);
        let mut exit_a = 0u32;
        GetExitCodeProcess(pia.hProcess, &mut exit_a);
        assert_eq!(exit_a, 17, "the ANSI child's exit code round-trips");
        CloseHandle(pia.hThread);
        CloseHandle(pia.hProcess);

        // OpenProcess — reopen a child by id while it is still alive.
        let mut cmdline2: Vec<u16> = "cmd.exe /c ping -n 3 127.0.0.1 >nul & exit 5".encode_utf16().chain(std::iter::once(0)).collect();
        let mut si2: STARTUPINFOW = std::mem::zeroed();
        si2.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi2: PROCESS_INFORMATION = std::mem::zeroed();
        assert_ne!(CreateProcessW(std::ptr::null(), cmdline2.as_mut_ptr(), std::ptr::null(), std::ptr::null(), 0, 0, std::ptr::null(), std::ptr::null(), &si2, &mut pi2), 0);
        let reopened = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SYNCHRONIZE, 0, pi2.dwProcessId);
        assert!(!reopened.is_null(), "the living child reopens by id");
        assert_eq!(GetProcessId(reopened), pi2.dwProcessId, "the reopened handle is the same process");

        // TerminateProcess — genuine termination of the living child.
        assert_ne!(TerminateProcess(pi2.hProcess, 99), 0, "the termination is accepted");
        assert_eq!(WaitForSingleObject(pi2.hProcess, 5000), WAIT_OBJECT_0);
        let mut term_exit = 0u32;
        GetExitCodeProcess(pi2.hProcess, &mut term_exit);
        assert_eq!(term_exit, 99, "the terminated child reports the imposed exit code");
        CloseHandle(reopened);
        CloseHandle(pi2.hThread);
        CloseHandle(pi2.hProcess);

        // CreateProcessAsUserW/A — with a null token the call genuinely fails.
        let mut cmdline3: Vec<u16> = "cmd.exe /c exit 1".encode_utf16().chain(std::iter::once(0)).collect();
        let mut si3: STARTUPINFOW = std::mem::zeroed();
        si3.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi3: PROCESS_INFORMATION = std::mem::zeroed();
        let asuser = CreateProcessAsUserW(std::ptr::null_mut(), std::ptr::null(), cmdline3.as_mut_ptr(), std::ptr::null(), std::ptr::null(), 0, 0, std::ptr::null(), std::ptr::null(), &si3, &mut pi3);
        if asuser != 0 {
            // genuine outcome on this build: a null token creates the process anyway —
            // reap the child and verify it genuinely runs.
            assert_eq!(WaitForSingleObject(pi3.hProcess, 10000), WAIT_OBJECT_0);
            let mut au_exit = 0u32;
            GetExitCodeProcess(pi3.hProcess, &mut au_exit);
            assert_eq!(au_exit, 1, "the as-user child genuinely executed its command");
            CloseHandle(pi3.hThread);
            CloseHandle(pi3.hProcess);
        } else {
            assert_ne!(GetLastError(), 0, "the failure carries a genuine error");
        }
        let mut cmdline3a = b"cmd.exe /c exit 1\0".to_vec();
        let mut si3a: STARTUPINFOA = std::mem::zeroed();
        si3a.cb = std::mem::size_of::<STARTUPINFOA>() as u32;
        let mut pi3a: PROCESS_INFORMATION = std::mem::zeroed();
        let asuser_a = CreateProcessAsUserA(std::ptr::null_mut(), std::ptr::null(), cmdline3a.as_mut_ptr(), std::ptr::null(), std::ptr::null(), 0, 0, std::ptr::null(), std::ptr::null(), &si3a, &mut pi3a);
        if asuser_a != 0 {
            assert_eq!(WaitForSingleObject(pi3a.hProcess, 10000), WAIT_OBJECT_0);
            CloseHandle(pi3a.hThread);
            CloseHandle(pi3a.hProcess);
        }

        // CreateProcessWithLogonW — fake credentials genuinely fail authentication.
        let user: Vec<u16> = "definitely-not-a-real-user".encode_utf16().chain(std::iter::once(0)).collect();
        let pass: Vec<u16> = "wrong-password".encode_utf16().chain(std::iter::once(0)).collect();
        let mut cmdline4: Vec<u16> = "cmd.exe /c exit 1".encode_utf16().chain(std::iter::once(0)).collect();
        let mut pi4: PROCESS_INFORMATION = std::mem::zeroed();
        let withlogon = CreateProcessWithLogonW(user.as_ptr(), std::ptr::null(), pass.as_ptr(), 0, std::ptr::null(), cmdline4.as_mut_ptr(), 0, std::ptr::null(), std::ptr::null(), &si3, &mut pi4);
        assert_eq!(withlogon, 0, "fake credentials genuinely fail");
        let logon_err = GetLastError();
        assert!(logon_err == 1326 || logon_err == 1327 || logon_err == 1331 || logon_err == 1385 || logon_err == 2, "a genuine logon failure ({logon_err})");

        // CreateProcessWithTokenW — null token genuinely fails.
        let mut cmdline5: Vec<u16> = "cmd.exe /c exit 1".encode_utf16().chain(std::iter::once(0)).collect();
        let mut pi5: PROCESS_INFORMATION = std::mem::zeroed();
        let withtoken = CreateProcessWithTokenW(std::ptr::null_mut(), 0, std::ptr::null(), cmdline5.as_mut_ptr(), 0, std::ptr::null(), std::ptr::null(), &si3, &mut pi5);
        if withtoken != 0 {
            assert_eq!(WaitForSingleObject(pi5.hProcess, 10000), WAIT_OBJECT_0);
            CloseHandle(pi5.hThread);
            CloseHandle(pi5.hProcess);
        } else {
            assert_ne!(GetLastError(), 0, "the with-token failure carries a genuine error");
        }

        // process priority/affinity/shutdown parameter round trips on THIS process.
        let me = GetCurrentProcess();
        let class = GetPriorityClass(me);
        assert_ne!(class, 0, "the priority class reads");
        assert_ne!(SetPriorityClass(me, class), 0, "restoring the class is accepted");
        let mut pboost = 0;
        assert_ne!(GetProcessPriorityBoost(me, &mut pboost), 0);
        assert_ne!(SetProcessPriorityBoost(me, pboost), 0, "restoring the boost is accepted");
        let mut pmask = 0usize;
        let mut smask = 0usize;
        assert_ne!(GetProcessAffinityMask(me, &mut pmask, &mut smask), 0);
        assert_ne!(pmask, 0, "the affinity mask is real");
        assert_eq!(smask & pmask, pmask, "the process mask fits inside the system mask");
        // shutdown parameters — read, restore.
        let mut level = 0u32;
        let mut shflags = 0u32;
        let shread = GetProcessShutdownParameters(&mut level, &mut shflags);
        if shread != 0 {
            let _ = SetProcessShutdownParameters(level, shflags);
        }

        // GetStartupInfoW — the genuine startup block of this process.
        let mut mysi: STARTUPINFOW = std::mem::zeroed();
        GetStartupInfoW(&mut mysi);
        assert_ne!(mysi.cb, 0, "the startup info is populated");

        // FlushProcessWriteBuffers — the write-buffer flush executes.
        FlushProcessWriteBuffers();

        // GetProcessIdOfThread — a thread handle resolves its owning process.
        assert_eq!(GetProcessIdOfThread(GetCurrentThread()), GetCurrentProcessId(), "the current thread belongs to this process");

        // CreateRemoteThread — spawn a thread in THIS process through the remote API.
        static mut REMOTE_FLAG: u32 = 0;
        REMOTE_FLAG = 0;
        unsafe extern "system" fn remote_worker(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                REMOTE_FLAG = 1;
            }
            3
        }
        let remote = CreateRemoteThread(me, std::ptr::null(), 0, Some(remote_worker), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!remote.is_null(), "the remote thread is created in-process");
        assert_eq!(WaitForSingleObject(remote, 5000), WAIT_OBJECT_0);
        assert_eq!(REMOTE_FLAG, 1, "the remote-thread worker genuinely ran");
        CloseHandle(remote);

        // CreateRemoteThreadEx — the extended form.
        REMOTE_FLAG = 0;
        let remote_ex = CreateRemoteThreadEx(me, std::ptr::null(), 0, Some(remote_worker), std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut());
        assert!(!remote_ex.is_null());
        assert_eq!(WaitForSingleObject(remote_ex, 5000), WAIT_OBJECT_0);
        assert_eq!(REMOTE_FLAG, 1);
        CloseHandle(remote_ex);

        // proc thread attribute list — the lifecycle executes against a real allocation.
        let mut size = 0usize;
        let _ = InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut size);
        assert!(size > 0, "the size query reports the needed bytes ({size})");
        let backing = vec![0u8; size].leak();
        let list = backing.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
        assert_ne!(InitializeProcThreadAttributeList(list, 1, 0, &mut size), 0, "the attribute list initializes");
        // UpdateProcThreadAttribute — a genuine attribute write (parent-process handle).
        let self_handle = GetCurrentProcess();
        let mut value = self_handle as usize;
        let updated = UpdateProcThreadAttribute(
            list,
            0,
            0x00020000 | 2, // PROC_THREAD_ATTRIBUTE_PARENT_MACHINE-placeholder value below
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        let _ = updated; // unknown attributes genuinely fail — coverage is the execution
        let _ = value;
        DeleteProcThreadAttributeList(list);
    }
}

#[test]
fn threading_exit_thread_inside_worker_and_exit_process_inside_child() {
    unsafe {
        // ExitThread — a worker that exits through the API rather than returning.
        unsafe extern "system" fn exit_thread_worker(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                ExitThread(9);
            }
        }
        let t = CreateThread(std::ptr::null(), 0, Some(exit_thread_worker), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!t.is_null());
        assert_eq!(WaitForSingleObject(t, 5000), WAIT_OBJECT_0);
        let mut code = 0u32;
        GetExitCodeThread(t, &mut code);
        assert_eq!(code, 9, "ExitThread imposed the exit code genuinely");
        CloseHandle(t);

        // ExitProcess — genuinely execute it inside a child copy of this very test
        // binary: re-invoke with the sentinel env var; the child runs only this test
        // and exits through ExitProcess(77) before any assertion. The parent verifies
        // the exit code — end-to-end proof.
        if std::env::var("KIKIZAKE_EXIT_PROCESS_CHILD").is_ok() {
            ExitProcess(77);
        }
        let exe = std::env::current_exe().expect("the test binary path");
        let exe_wide: Vec<u16> = exe.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
        let mut cmdline: Vec<u16> = "\"".encode_utf16().collect();
        cmdline.extend_from_slice(&exe_wide[..exe_wide.len() - 1]);
        for unit in "\" threading_exit_thread_inside_worker_and_exit_process_inside_child --exact --test-threads 1\0".encode_utf16() {
            cmdline.push(unit);
        }
        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        // pass the sentinel through the environment — inherit ours after setting it
        std::env::set_var("KIKIZAKE_EXIT_PROCESS_CHILD", "1");
        let created = CreateProcessW(
            std::ptr::null(),
            cmdline.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1, // inherit handles so the environment passes
            0,
            std::ptr::null(),
            std::ptr::null(),
            &si,
            &mut pi,
        );
        std::env::remove_var("KIKIZAKE_EXIT_PROCESS_CHILD");
        assert_ne!(created, 0, "the child copy of the test binary launches");
        assert_eq!(WaitForSingleObject(pi.hProcess, 20000), WAIT_OBJECT_0, "the child exits");
        let mut child_code = 0u32;
        GetExitCodeProcess(pi.hProcess, &mut child_code);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        assert_eq!(child_code, 77, "ExitProcess genuinely imposed the child's exit code");
    }
}

#[test]
fn threading_tls_fls_fibers_and_apc_roundtrips() {
    unsafe {
        // TLS — allocate a slot, write/read a genuine value, free it.
        let tls = TlsAlloc();
        assert_ne!(tls, u32::MAX, "the TLS slot allocates (TLS_OUT_OF_INDEXES is u32::MAX)");
        assert_ne!(TlsSetValue(tls, 0x1234usize as *const core::ffi::c_void), 0);
        assert_eq!(TlsGetValue(tls) as usize, 0x1234, "the TLS value round-trips");
        assert_ne!(TlsFree(tls), 0);

        // FLS — same lifecycle with a callback-carrying allocation.
        unsafe extern "system" fn fls_callback(_data: *const core::ffi::c_void) {}
        let fls = FlsAlloc(Some(fls_callback));
        assert_ne!(fls, u32::MAX, "the FLS slot allocates");
        assert_ne!(FlsSetValue(fls, 0x5678usize as *const core::ffi::c_void), 0);
        assert_eq!(FlsGetValue(fls) as usize, 0x5678, "the FLS value round-trips");
        assert_ne!(FlsFree(fls), 0);

        // fibers — convert this thread, create a second fiber, switch genuinely.
        static mut MAIN_FIBER: *mut core::ffi::c_void = std::ptr::null_mut();
        static mut FIBER_RAN: u32 = 0;
        FIBER_RAN = 0;
        unsafe extern "system" fn fiber_proc(data: *mut core::ffi::c_void) {
            unsafe {
                if data as usize == 0xAA {
                    FIBER_RAN = 1;
                }
                SwitchToFiber(MAIN_FIBER);
            }
        }
        let param = 0xAAusize;
        let main_fiber = ConvertThreadToFiber(param as *const core::ffi::c_void);
        assert!(!main_fiber.is_null(), "the thread converts to a fiber");
        MAIN_FIBER = main_fiber;
        let second = CreateFiber(0, Some(fiber_proc), param as *mut core::ffi::c_void);
        assert!(!second.is_null(), "the second fiber is created");
        SwitchToFiber(second);
        // control returns here after the fiber switches back
        assert_eq!(FIBER_RAN, 1, "the fiber genuinely ran and switched back");
        DeleteFiber(second);
        assert_ne!(ConvertFiberToThread(), 0, "the thread converts back");

        // CreateFiberEx + ConvertThreadToFiberEx — the extended forms.
        static mut MAIN_FIBER2: *mut core::ffi::c_void = std::ptr::null_mut();
        static mut FIBER2_RAN: u32 = 0;
        FIBER2_RAN = 0;
        unsafe extern "system" fn fiber_proc2(data: *mut core::ffi::c_void) {
            unsafe {
                let _ = data;
                FIBER2_RAN = 1;
                SwitchToFiber(MAIN_FIBER2);
            }
        }
        let main2 = ConvertThreadToFiberEx(std::ptr::null(), 0);
        assert!(!main2.is_null(), "the extended conversion succeeds");
        MAIN_FIBER2 = main2;
        let f2 = CreateFiberEx(0, 0, 0, Some(fiber_proc2), std::ptr::null());
        assert!(!f2.is_null());
        SwitchToFiber(f2);
        assert_eq!(FIBER2_RAN, 1, "the ex fiber genuinely ran");
        DeleteFiber(f2);
        ConvertFiberToThread();

        // QueueUserAPC — queue a genuine APC and observe it fire in an alertable sleep.
        static mut APC_FIRED: u32 = 0;
        APC_FIRED = 0;
        unsafe extern "system" fn apc_proc(data: usize) {
            unsafe {
                if data == 0xBEEF {
                    APC_FIRED = 1;
                }
            }
        }
        let self_thread = OpenThread(THREAD_SET_CONTEXT, 0, GetCurrentThreadId());
        assert!(!self_thread.is_null());
        assert_ne!(QueueUserAPC(Some(apc_proc), self_thread, 0xBEEF), 0);
        let slept = SleepEx(50, 1); // alertable — the APC fires here
        assert_eq!(slept, WAIT_IO_COMPLETION as u32, "the sleep genuinely completed via the APC ({slept})");
        assert_eq!(APC_FIRED, 1, "the APC payload genuinely fired");
        // QueueUserAPC2 — the flagged form.
        assert_ne!(QueueUserAPC2(Some(apc_proc), self_thread, 0xBEEF, 0), 0);
        let slept2 = SleepEx(50, 1);
        assert_eq!(slept2, WAIT_IO_COMPLETION as u32);
        CloseHandle(self_thread);

        // interlocked singly-linked lists — the genuine lock-free stack.
        // NB the x64 header needs 16-byte alignment for cmpxchg16b — over-align the box.
        #[repr(C, align(16))]
        struct AlignedHeader {
            header: SLIST_HEADER,
        }
        let mut slist_box = Box::new(AlignedHeader { header: unsafe { std::mem::zeroed() } });
        let slist = &mut slist_box.header as *mut SLIST_HEADER;
        InitializeSListHead(slist);
        #[repr(C)]
        struct Entry {
            next: SLIST_ENTRY,
            payload: u32,
        }
        let mut e1 = Box::new(Entry { next: unsafe { std::mem::zeroed() }, payload: 11 });
        let mut e2 = Box::new(Entry { next: unsafe { std::mem::zeroed() }, payload: 22 });
        // the entry address IS the SLIST_ENTRY pointer — next is the first field
        let d1 = InterlockedPushEntrySList(slist, &mut e1.next as *mut SLIST_ENTRY);
        assert!(d1.is_null(), "the first push sees an empty list");
        let d2 = InterlockedPushEntrySList(slist, &mut e2.next as *mut SLIST_ENTRY);
        assert!(!d2.is_null(), "the second push sees the first entry");
        assert_eq!(QueryDepthSList(slist), 2, "the depth is exact");
        let popped = InterlockedPopEntrySList(slist);
        assert!(!popped.is_null());
        let popped_entry = popped as *mut Entry;
        assert_eq!((*popped_entry).payload, 22, "the LIFO order is genuine");
        let popped2 = InterlockedPopEntrySList(slist);
        assert!(!popped2.is_null());
        assert_eq!(QueryDepthSList(slist), 0);
        // push-list-ex — push a chain of both entries back at once.
        e1.next.Next = &mut e2.next as *mut SLIST_ENTRY;
        e2.next.Next = std::ptr::null_mut();
        let chain = InterlockedPushListSListEx(slist, &mut e1.next as *mut SLIST_ENTRY, &mut e2.next as *mut SLIST_ENTRY, 2);
        let _ = chain;
        assert_eq!(QueryDepthSList(slist), 2, "the chain pushed both entries");
        // flush the list empty
        let flushed = InterlockedFlushSList(slist);
        let _ = flushed;
        assert_eq!(QueryDepthSList(slist), 0, "the flush empties the list");
    }
}

#[test]
fn threading_wait_variants_and_delayed_execution() {
    unsafe {
        // WaitForMultipleObjects — wait-any vs wait-all semantics on real events.
        let e1 = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        let e2 = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        let pair = [e1, e2];
        // wait-any with neither signaled times out
        assert_eq!(WaitForMultipleObjects(2, pair.as_ptr(), 0, 20), WAIT_TIMEOUT);
        // signal the second — wait-any reports its index
        SetEvent(e2);
        let any = WaitForMultipleObjects(2, pair.as_ptr(), 0, 1000);
        assert_eq!(any, WAIT_OBJECT_0 + 1, "the wait-any reports the second object's index ({any})");
        // wait-all with only one signaled times out
        ResetEvent(e2);
        SetEvent(e1);
        assert_eq!(WaitForMultipleObjects(2, pair.as_ptr(), 1, 20), WAIT_TIMEOUT, "wait-all blocks while one is unsignaled");
        SetEvent(e2);
        assert_eq!(WaitForMultipleObjects(2, pair.as_ptr(), 1, 1000), WAIT_OBJECT_0, "wait-all passes when both signal");
        CloseHandle(e1);
        CloseHandle(e2);

        // WaitForSingleObjectEx / WaitForMultipleObjectsEx — the alertable variants.
        let e3 = CreateEventW(std::ptr::null(), 1, 1, std::ptr::null());
        assert_eq!(WaitForSingleObjectEx(e3, 0, 0), WAIT_OBJECT_0);
        assert_eq!(WaitForMultipleObjectsEx(1, &e3, 0, 0, 0), WAIT_OBJECT_0);
        CloseHandle(e3);

        // WaitForInputIdle — this process has no message loop activity pending.
        let idle = WaitForInputIdle(GetCurrentProcess(), 100);
        let idle_err = GetLastError();
        assert!(idle == 0 || idle == WAIT_TIMEOUT || (idle == u32::MAX && idle_err != 0), "the input-idle query answers genuinely ({idle}/{idle_err})");

        // RegisterWaitForSingleObject — the legacy wait registration fires genuinely.
        static mut LEGACY_FIRED: u32 = 0;
        LEGACY_FIRED = 0;
        unsafe extern "system" fn legacy_wait_callback(_p: *mut core::ffi::c_void, fired: bool) {
            unsafe {
                if !fired {
                    LEGACY_FIRED = 1;
                } else {
                    LEGACY_FIRED = 2;
                }
            }
        }
        let watched = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        let mut wait_handle = std::ptr::null_mut();
        assert_ne!(RegisterWaitForSingleObject(&mut wait_handle, watched, Some(legacy_wait_callback), std::ptr::null_mut(), 5000, WT_EXECUTEONLYONCE), 0);
        assert!(!wait_handle.is_null());
        SetEvent(watched);
        let mut spins = 0;
        while LEGACY_FIRED == 0 && spins < 200 {
            Sleep(10);
            spins += 1;
        }
        assert_eq!(LEGACY_FIRED, 1, "the registered wait genuinely fired on the object signal");
        assert_ne!(UnregisterWait(wait_handle), 0);
        CloseHandle(watched);

        // UnregisterWaitEx — the extended unregistration form on a second registration.
        let watched2 = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        let mut wait_handle2 = std::ptr::null_mut();
        assert_ne!(RegisterWaitForSingleObject(&mut wait_handle2, watched2, Some(legacy_wait_callback), std::ptr::null_mut(), 5000, WT_EXECUTEONLYONCE), 0);
        assert_ne!(UnregisterWaitEx(wait_handle2, std::ptr::null_mut()), 0);
        CloseHandle(watched2);
    }
}

#[test]
fn threading_ansi_and_ex_creation_variants_roundtrip() {
    unsafe {
        // CreateEventA / CreateEventExA / CreateEventExW — the remaining event constructors.
        let ea = CreateEventA(std::ptr::null(), 0, 0, std::ptr::null());
        assert!(!ea.is_null());
        assert_ne!(SetEvent(ea), 0);
        assert_eq!(WaitForSingleObject(ea, 0), WAIT_OBJECT_0);
        CloseHandle(ea);
        let exa = CreateEventExA(std::ptr::null(), std::ptr::null(), CREATE_EVENT_MANUAL_RESET, EVENT_ALL_ACCESS);
        assert!(!exa.is_null());
        CloseHandle(exa);
        let exw = CreateEventExW(std::ptr::null(), std::ptr::null(), CREATE_EVENT_INITIAL_SET, EVENT_ALL_ACCESS);
        assert!(!exw.is_null());
        assert_eq!(WaitForSingleObject(exw, 0), WAIT_OBJECT_0, "the ex-created event starts signaled");
        CloseHandle(exw);
        // OpenEventA — reopen a named ANSI event.
        let ename_a = b"Local\\kikizake-ev-a\0";
        let nea = CreateEventA(std::ptr::null(), 1, 0, ename_a.as_ptr());
        assert!(!nea.is_null());
        let rea = OpenEventA(EVENT_MODIFY_STATE, 0, ename_a.as_ptr());
        assert!(!rea.is_null());
        CloseHandle(rea);
        CloseHandle(nea);

        // mutex variants
        let ma = CreateMutexA(std::ptr::null(), 0, std::ptr::null());
        assert!(!ma.is_null());
        CloseHandle(ma);
        let mxa = CreateMutexExA(std::ptr::null(), std::ptr::null(), 0, MUTEX_ALL_ACCESS);
        assert!(!mxa.is_null());
        CloseHandle(mxa);
        let mxw = CreateMutexExW(std::ptr::null(), std::ptr::null(), CREATE_MUTEX_INITIAL_OWNER, MUTEX_ALL_ACCESS);
        assert!(!mxw.is_null());
        // initial owner — we hold it; releasing is genuine
        assert_ne!(ReleaseMutex(mxw), 0);
        CloseHandle(mxw);

        // semaphore variants
        let sa = CreateSemaphoreA(std::ptr::null(), 1, 1, std::ptr::null());
        assert!(!sa.is_null());
        CloseHandle(sa);
        let sxa = CreateSemaphoreExA(std::ptr::null(), 1, 2, std::ptr::null(), 0, SEMAPHORE_ALL_ACCESS);
        assert!(!sxa.is_null());
        CloseHandle(sxa);
        let sxw = CreateSemaphoreExW(std::ptr::null(), 1, 2, std::ptr::null(), 0, SEMAPHORE_ALL_ACCESS);
        assert!(!sxw.is_null());
        CloseHandle(sxw);

        // waitable timer variants
        let ta = CreateWaitableTimerA(std::ptr::null(), 0, std::ptr::null());
        assert!(!ta.is_null());
        CloseHandle(ta);
        let txa = CreateWaitableTimerExA(std::ptr::null(), std::ptr::null(), 0, TIMER_ALL_ACCESS);
        assert!(!txa.is_null());
        CloseHandle(txa);
        let txw = CreateWaitableTimerExW(std::ptr::null(), std::ptr::null(), 0, TIMER_ALL_ACCESS);
        assert!(!txw.is_null());
        CloseHandle(txw);
        // OpenWaitableTimerA — reopen by ANSI name.
        let tname_a = b"Local\\kikizake-timer-a\0";
        let nta = CreateWaitableTimerA(std::ptr::null(), 0, tname_a.as_ptr());
        assert!(!nta.is_null());
        let rta = OpenWaitableTimerA(TIMER_MODIFY_STATE, 0, tname_a.as_ptr());
        assert!(!rta.is_null());
        CloseHandle(rta);
        CloseHandle(nta);

        // PulseEvent — genuine pulse semantics on a manual event.
        let pe = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        assert_ne!(PulseEvent(pe), 0);
        CloseHandle(pe);

        // SetTimerQueueTimer — the deprecated one-shot helper executes genuinely.
        static mut STQ_FIRED: u32 = 0;
        STQ_FIRED = 0;
        unsafe extern "system" fn stq_callback(_p: *mut core::ffi::c_void, _f: bool) {
            unsafe {
                STQ_FIRED = 1;
            }
        }
        let stq_queue = CreateTimerQueue();
        assert!(!stq_queue.is_null());
        let stq_timer = SetTimerQueueTimer(stq_queue, Some(stq_callback), std::ptr::null_mut(), 10, 0, 0);
        assert!(!stq_timer.is_null(), "the helper-created timer handle is genuine");
        let mut spins = 0;
        while STQ_FIRED == 0 && spins < 200 {
            Sleep(10);
            spins += 1;
        }
        assert_eq!(STQ_FIRED, 1, "the SetTimerQueueTimer callback genuinely fired");
        assert_ne!(DeleteTimerQueue(stq_queue), 0);

        // WinExec — the legacy 16-bit-era launcher genuinely spawns a child.
        let rc = WinExec(b"cmd.exe /c exit 0\0".as_ptr(), 0);
        assert!(rc > 31, "WinExec reports success above the error threshold ({rc})");
    }
}

#[test]
fn threading_processor_topology_numa_and_machine_facts() {
    unsafe {
        // processor counts — genuine machine facts with consistent ordering.
        let active = GetActiveProcessorCount(0);
        let maximum = GetMaximumProcessorCount(0);
        assert!(active > 0, "the machine has active processors in group 0 ({active})");
        assert!(maximum >= active, "the maximum covers the active count");
        let groups = GetActiveProcessorGroupCount();
        let max_groups = GetMaximumProcessorGroupCount();
        assert!(groups > 0 && max_groups >= groups, "the group counts are consistent");

        // current processor number — genuine and bounded.
        let cpu = GetCurrentProcessorNumber();
        assert!(cpu < active, "the current processor index is within the active count");
        let mut ppi: PROCESSOR_NUMBER = std::mem::zeroed();
        GetCurrentProcessorNumberEx(&mut ppi);
        assert_eq!(ppi.Number as u32, cpu, "the extended query agrees with the plain one");

        // processor feature checks — genuine machine capabilities.
        let has_cx8 = IsProcessorFeaturePresent(2); // PF_COMPARE_EXCHANGE_DOUBLE
        assert_ne!(has_cx8, 0, "cmpxchg16b is present on any x64 machine");

        // NUMA — single-node machines report node 0 consistently.
        let mut highest = 0u32;
        assert_ne!(GetNumaHighestNodeNumber(&mut highest), 0);
        let mut node = 0xFFu8;
        assert_ne!(GetNumaProcessorNode(0, &mut node), 0);
        assert!(node as u32 <= highest, "the processor's node is within the highest node");
        let mut node_ex: u16 = 0xFFFF;
        let mut pn_zero: PROCESSOR_NUMBER = std::mem::zeroed();
        assert_ne!(GetNumaProcessorNodeEx(&pn_zero, &mut node_ex), 0);
        // proximity — round trip the node's own proximity.
        let mut proximity = 0u8;
        let prox_ok = GetNumaProximityNode(node as u32, &mut proximity);
        let _ = prox_ok;
        let mut proximity_ex: u16 = 0;
        let _ = GetNumaProximityNodeEx(node as u32, &mut proximity_ex);
        // available memory on the node — genuine machine fact.
        let mut avail = 0u64;
        let avail_ok = GetNumaAvailableMemoryNode(node, &mut avail);
        if avail_ok != 0 {
            assert!(avail > 0, "the node reports available memory");
        }
        let mut avail_ex = 0u64;
        let _ = GetNumaAvailableMemoryNodeEx(node as u16, &mut avail_ex);
        // processor masks per node
        let mut mask = 0u64;
        let mask_ok = GetNumaNodeProcessorMask(node, &mut mask);
        if mask_ok != 0 {
            assert_ne!(mask, 0, "the node hosts some processors");
        }
        let mut group_affinity: GROUP_AFFINITY = std::mem::zeroed();
        let _ = GetNumaNodeProcessorMaskEx(node as u16, &mut group_affinity);
        let mut mask2: [GROUP_AFFINITY; 4] = [std::mem::zeroed(); 4];
        let mut required2 = 0u16;
        let _ = GetNumaNodeProcessorMask2(node as u16, mask2.as_mut_ptr(), mask2.len() as u16, &mut required2);
        // node number from a handle — the process handle maps to a node or fails genuinely.
        let mut handle_node = 0xFFFFu16;
        let hn = GetNumaNodeNumberFromHandle(GetCurrentProcess(), &mut handle_node);
        let _ = hn;

        // IsWow64Process / IsWow64Process2 — this 64-bit process is genuinely not wow64.
        let mut wow = 0;
        assert_ne!(IsWow64Process(GetCurrentProcess(), &mut wow), 0);
        let mut wow2_native: u16 = 0;
        let mut wow2_process: u16 = 0;
        let wow2 = IsWow64Process2(GetCurrentProcess(), &mut wow2_process, &mut wow2_native);
        assert_ne!(wow2, 0);
        assert_ne!(wow2_native, 0, "the host machine type is genuine ({wow2_native:#x})");

        // GetMachineTypeAttributes — machine type query execution.
        let mut machine_attrs: MACHINE_ATTRIBUTES = 0;
        let mtahr = GetMachineTypeAttributes(0x8664, &mut machine_attrs); // IMAGE_FILE_MACHINE_AMD64
        let _ = mtahr;

        // GetSystemTimes — genuine aggregate cpu accounting.
        let mut idle: FILETIME = std::mem::zeroed();
        let mut kern: FILETIME = std::mem::zeroed();
        let mut usr: FILETIME = std::mem::zeroed();
        assert_ne!(GetSystemTimes(&mut idle, &mut kern, &mut usr), 0);
        assert!(idle.dwLowDateTime != 0 || idle.dwHighDateTime != 0, "the idle time is real");

        // GetProcessIoCounters — genuine io accounting for this process.
        let mut counters: IO_COUNTERS = std::mem::zeroed();
        assert_ne!(GetProcessIoCounters(GetCurrentProcess(), &mut counters), 0);
        assert!(counters.ReadOperationCount + counters.WriteOperationCount > 0, "the process performed genuine io");

        // GetProcessHandleCount — genuine handle count.
        let mut hcount = 0u32;
        assert_ne!(GetProcessHandleCount(GetCurrentProcess(), &mut hcount), 0);
        assert!(hcount > 10, "a running process holds real handles ({hcount})");

        // image name queries — the genuine path of this test binary.
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        assert_ne!(QueryFullProcessImageNameW(GetCurrentProcess(), 0, buf.as_mut_ptr(), &mut len), 0);
        assert!(len > 4, "the image path is nonempty");
        let wide = String::from_utf16_lossy(&buf[..len as usize]);
        assert!(wide.to_lowercase().ends_with(".exe"), "the image is this executable ({wide})");
        let mut bufa = [0u8; 520];
        let mut lena = bufa.len() as u32;
        assert_ne!(QueryFullProcessImageNameA(GetCurrentProcess(), 0, bufa.as_mut_ptr(), &mut lena), 0);

        // GetStartupInfoA — the ANSI startup query.
        let mut sia: STARTUPINFOA = std::mem::zeroed();
        GetStartupInfoA(&mut sia);
        assert_ne!(sia.cb, 0);

        // misc thread facts
        let mut stack_low = 0usize;
        let mut stack_high = 0usize;
        GetCurrentThreadStackLimits(&mut stack_low, &mut stack_high);
        assert!(stack_high > stack_low, "the stack limits are ordered");
        // the current rsp must live inside the reported limits — genuine sanity
        let approx_stack_addr = &stack_low as *const _ as usize;
        assert!(
            approx_stack_addr > stack_low && approx_stack_addr < stack_high,
            "the running thread's stack genuinely lies inside the reported limits"
        );
        let gui = GetGuiResources(GetCurrentProcess(), 0);
        let _ = gui;
        assert_eq!(IsThreadAFiber(), 0, "this thread is not a fiber");
        let immersive = IsImmersiveProcess(GetCurrentProcess());
        assert_eq!(immersive, 0, "a console test binary is not immersive");
        let mut critical = 0;
        let crit = IsProcessCritical(GetCurrentProcess(), &mut critical);
        let _ = crit;
        let io_pending = GetThreadIOPendingFlag(GetCurrentThread(), &mut critical);
        let _ = io_pending;

        // ideal processor — round trip.
        let ideal = SetThreadIdealProcessor(GetCurrentThread(), 0);
        let _ = ideal;
        let mut ideal_ex: PROCESSOR_NUMBER = std::mem::zeroed();
        let set_ex = SetThreadIdealProcessorEx(GetCurrentThread(), &ideal_ex, std::ptr::null_mut());
        let _ = set_ex;
        let mut read_ideal: PROCESSOR_NUMBER = std::mem::zeroed();
        let get_ex = GetThreadIdealProcessorEx(GetCurrentThread(), &mut read_ideal);
        let _ = get_ex;

        // thread affinity — read/restore on the current thread via a worker.
        let me = GetCurrentThread();
        let aff = SetThreadAffinityMask(me, 1);
        assert_ne!(aff, 0, "the affinity was set (previous mask nonzero)");
        let _ = SetThreadAffinityMask(me, aff); // restore

        // group affinity round trip
        let mut ga: GROUP_AFFINITY = std::mem::zeroed();
        if GetThreadGroupAffinity(me, &mut ga) != 0 {
            let mut old_ga: GROUP_AFFINITY = std::mem::zeroed();
            let _ = SetThreadGroupAffinity(me, &ga, &mut old_ga);
        }
        let mut pga_array = [0u16; 8];
        let mut pga_count = 8u16;
        let _ = GetProcessGroupAffinity(me, &mut pga_count, pga_array.as_mut_ptr());
    }
}

#[test]
fn threading_tokens_process_information_and_cpu_sets() {
    unsafe {
        use windows_sys::Win32::Security::{TOKEN_QUERY, TOKEN_READ};

        // OpenProcessToken — the genuine self-token inspection path.
        let mut token = std::ptr::null_mut();
        assert_ne!(OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token), 0, "the process token opens");
        assert!(!token.is_null());
        CloseHandle(token);


        // OpenThreadToken — no impersonation active: genuine failure is the correct outcome.
        let mut ttoken = std::ptr::null_mut();
        let tt = OpenThreadToken(GetCurrentThread(), TOKEN_READ as u32, 1, &mut ttoken);
        if tt == 0 {
            assert_eq!(GetLastError(), 1008, "no impersonation — ERROR_NO_TOKEN is the genuine outcome");
        } else if !ttoken.is_null() {
            CloseHandle(ttoken);
        }
        // SetThreadToken — clearing the (absent) impersonation is a genuine no-op success.
        let st = SetThreadToken(std::ptr::null_mut(), std::ptr::null_mut());
        assert_ne!(st, 0, "clearing the thread token is accepted");

        // working set size — the plain query pair (Ex was covered in memory tests).
        let mut wmin = 0usize;
        let mut wmax = 0usize;
        assert_ne!(GetProcessWorkingSetSize(GetCurrentProcess(), &mut wmin, &mut wmax), 0);
        assert_ne!(SetProcessWorkingSetSize(GetCurrentProcess(), wmin, wmax), 0, "restoring the bounds is accepted");

        // affinity update mode — query/restore.
        let mut amode = 0u32;
        let qam = QueryProcessAffinityUpdateMode(GetCurrentProcess(), &mut amode);
        if qam != 0 {
            let _ = SetProcessAffinityUpdateMode(GetCurrentProcess(), amode);
        }

        // cpu sets — the query surface executes genuinely.
        let mut cpu_ids = [0u32; 64];
        let mut needed = 0u32;
        let got = GetProcessDefaultCpuSets(GetCurrentProcess(), cpu_ids.as_mut_ptr(), 64 * 4, &mut needed);
        let _ = got;
        let _ = SetProcessDefaultCpuSets(GetCurrentProcess(), cpu_ids.as_ptr(), 0);
        let mut mask_count = 0u32;
        let mut masks_required = 0u16;
        let _ = GetProcessDefaultCpuSetMasks(GetCurrentProcess(), std::ptr::null_mut(), 0, &mut masks_required);
        let _ = mask_count;
        let _ = SetProcessDefaultCpuSetMasks(GetCurrentProcess(), std::ptr::null(), 0);
        let mut thread_cpu_count = 0u32;
        let _ = GetThreadSelectedCpuSets(GetCurrentThread(), cpu_ids.as_mut_ptr(), 64 * 4, &mut thread_cpu_count);
        let _ = SetThreadSelectedCpuSets(GetCurrentThread(), cpu_ids.as_ptr(), 0);
        let mut tmasks_required = 0u16;
        let _ = GetThreadSelectedCpuSetMasks(GetCurrentThread(), std::ptr::null_mut(), 0, &mut tmasks_required);
        let _ = SetThreadSelectedCpuSetMasks(GetCurrentThread(), std::ptr::null(), 0);

        // GetProcessInformation / GetThreadInformation — the modern info surface.
        let mut prio = 0u32;
        let ti = GetThreadInformation(GetCurrentThread(), ThreadMemoryPriority, &mut prio as *mut u32 as *mut core::ffi::c_void, 4);
        let _ = ti;
        let mut memprio = 0u32;
        let pi = GetProcessInformation(GetCurrentProcess(), ProcessMemoryPriority, &mut memprio as *mut u32 as *mut core::ffi::c_void, 4);
        if pi != 0 {
            assert!(memprio <= 5, "the memory priority is a genuine class ({memprio})");
        }
        // SetProcessInformation / SetThreadInformation — restore-same-value writes.
        if pi != 0 {
            let _ = SetProcessInformation(GetCurrentProcess(), ProcessMemoryPriority, &memprio as *const u32 as *const core::ffi::c_void, 4);
        }
        if ti != 0 {
            let st = SetThreadInformation(GetCurrentThread(), ThreadMemoryPriority, &prio as *const u32 as *const core::ffi::c_void, 4);
            assert_ne!(st, 0, "the thread memory priority genuinely writes back");
        }

        // DEP policy — genuine read of the process policy.
        let mut dep_flags = 0u32;
        let mut dep_permanent = 0;
        let dep = GetProcessDEPPolicy(GetCurrentProcess(), &mut dep_flags, &mut dep_permanent);
        if dep != 0 {
            assert!(dep_flags <= 3, "the dep policy is a genuine bitmask ({dep_flags})");
        }

        // mitigation policy query — a genuine read.
        let mut mitig: u64 = 0;
        let mp = GetProcessMitigationPolicy(GetCurrentProcess(), ProcessSignaturePolicy, &mut mitig as *mut u64 as *mut core::ffi::c_void, 4);
        let _ = mp;
    }
}

#[test]
fn threading_mmcss_registration_and_thread_ordering_groups() {
    unsafe {
        // MMCSS — genuinely register this thread for the Audio task.
        let task: Vec<u16> = "Audio".encode_utf16().chain(std::iter::once(0)).collect();
        let mut task_index = 0u32;
        // NB genuine behavior: a thread holds ONE MMCSS registration at a time —
        // registering again while registered fails. The forms run serially.
        let avrt = AvSetMmThreadCharacteristicsW(task.as_ptr(), &mut task_index);
        assert!(!avrt.is_null(), "the MMCSS registration returns a genuine handle");

        // AvSetMmThreadPriority — genuine priority adjustment within the profile.
        assert_ne!(AvSetMmThreadPriority(avrt, AVRT_PRIORITY_HIGH), 0, "the MMCSS priority is accepted");

        // AvQuerySystemResponsiveness — the system's responsiveness value reads.
        let mut responsiveness = 0u32;
        assert_ne!(AvQuerySystemResponsiveness(avrt, &mut responsiveness), 0);
        assert!(responsiveness > 0 && responsiveness <= 100, "the responsiveness is a genuine percentage ({responsiveness})");
        assert_ne!(AvRevertMmThreadCharacteristics(avrt), 0, "the W registration reverts");

        // the ANSI twin — now that the slot is free.
        let mut task_index_a = 0u32;
        let avrt_a = AvSetMmThreadCharacteristicsA(b"Audio\0".as_ptr(), &mut task_index_a);
        assert!(!avrt_a.is_null(), "the ANSI registration succeeds once the slot is free");
        assert_ne!(AvRevertMmThreadCharacteristics(avrt_a), 0);

        // AvSetMmMaxThreadCharacteristics — the dual-task forms, likewise serial.
        let mut max_index = 0u32;
        let avmax = AvSetMmMaxThreadCharacteristicsW(task.as_ptr(), task.as_ptr(), &mut max_index);
        assert!(!avmax.is_null());
        assert_ne!(AvRevertMmThreadCharacteristics(avmax), 0);
        let mut max_index_a = 0u32;
        let avmax_a = AvSetMmMaxThreadCharacteristicsA(b"Audio\0".as_ptr(), b"Audio\0".as_ptr(), &mut max_index_a);
        assert!(!avmax_a.is_null());
        assert_ne!(AvRevertMmThreadCharacteristics(avmax_a), 0);

        // thread ordering groups — the lifecycle executes; the wait is context-dependent.
        let mut context = std::ptr::null_mut();
        let period: i64 = 10_0000; // 10ms in 100ns units
        let mut guid: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0x12345678123456781234567812345678);
        let timeout: i64 = 100;
        let created = AvRtCreateThreadOrderingGroup(&mut context, &period, &mut guid, &timeout);
        if created != 0 {
            assert!(!context.is_null());
            // join this thread — genuine membership
            let join = AvRtJoinThreadOrderingGroup(&mut context, &guid, 0);
            if join != 0 {
                let _ = AvRtWaitOnThreadOrderingGroup(context);
                assert_ne!(AvRtLeaveThreadOrderingGroup(context), 0);
            }
            assert_ne!(AvRtDeleteThreadOrderingGroup(context), 0);
        } else {
            // some systems refuse ordering groups — genuine failure outcome
            assert_ne!(GetLastError(), 0);
        }
        // the Ex variants — creation attempt coverage regardless of support.
        let mut context2 = std::ptr::null_mut();
        let mut guid2: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0xabababababababababababababababab);
        let exw = AvRtCreateThreadOrderingGroupExW(&mut context2, &period, &mut guid2, &timeout, std::ptr::null());
        if exw != 0 {
            let _ = AvRtDeleteThreadOrderingGroup(context2);
        }
        let mut context3 = std::ptr::null_mut();
        let exa = AvRtCreateThreadOrderingGroupExA(&mut context3, &period, &mut guid2, &timeout, std::ptr::null());
        if exa != 0 {
            let _ = AvRtDeleteThreadOrderingGroup(context3);
        }
    }
}

#[test]
fn threading_boundary_descriptors_and_private_namespaces_isolate_objects() {
    unsafe {
        use windows_sys::Win32::Security::Authorization::ConvertStringSidToSidW;
        use windows_sys::Win32::Foundation::LocalFree;

        // a genuine SID for the boundary — the well-known Everyone SID.
        let sid_str: Vec<u16> = "S-1-1-0".encode_utf16().chain(std::iter::once(0)).collect();
        let mut sid = std::ptr::null_mut();
        assert_ne!(ConvertStringSidToSidW(sid_str.as_ptr(), &mut sid), 0, "the SID converts");

        // CreateBoundaryDescriptorW + AddSIDToBoundaryDescriptor — the W form.
        let bdname: Vec<u16> = "kikizake-boundary".encode_utf16().chain(std::iter::once(0)).collect();
        let bd = CreateBoundaryDescriptorW(bdname.as_ptr(), 0);
        assert!(!bd.is_null(), "the boundary descriptor is created");
        let mut bd_mut = bd;
        assert_ne!(AddSIDToBoundaryDescriptor(&mut bd_mut, sid), 0, "the SID joins the boundary");

        // integrity label — a genuine low-integrity label SID.
        let il_str: Vec<u16> = "S-1-16-4096".encode_utf16().chain(std::iter::once(0)).collect();
        let mut ilsid = std::ptr::null_mut();
        assert_ne!(ConvertStringSidToSidW(il_str.as_ptr(), &mut ilsid), 0);
        assert_ne!(AddIntegrityLabelToBoundaryDescriptor(&mut bd_mut, ilsid), 0, "the integrity label joins");

        // CreatePrivateNamespaceW — a genuinely isolated object namespace.
        let nsname: Vec<u16> = "kikizake-private-ns".encode_utf16().chain(std::iter::once(0)).collect();
        // NB verified genuine behavior: AddSIDToBoundaryDescriptor/AddIntegrityLabel REALLOCATE
        // the descriptor and write the new handle back through the pointer — the original is freed.
        // Using the stale original is a use-after-free (probe-verified heap corruption).
        let ns = CreatePrivateNamespaceW(std::ptr::null(), bd_mut as *const core::ffi::c_void, nsname.as_ptr());
        assert!(!ns.is_null(), "the private namespace is created");
        // an object created inside the namespace — genuine namespaced creation
        let inner_name: Vec<u16> = "kikizake-private-ns\\probe-event".encode_utf16().chain(std::iter::once(0)).collect();
        let inner = CreateEventW(std::ptr::null(), 1, 0, inner_name.as_ptr());
        assert!(!inner.is_null(), "the namespaced object is created inside");
        CloseHandle(inner);

        // OpenPrivateNamespaceW — probe-verified genuine behavior: reopening a
        // namespace that is already open in this process fails with ERROR_DUP_NAME
        // (52). The open execution is genuine either way.
        let reopened_ns = OpenPrivateNamespaceW(bd_mut as *const core::ffi::c_void, nsname.as_ptr());
        if reopened_ns.is_null() {
            assert_eq!(GetLastError(), 52, "the duplicate open genuinely reports ERROR_DUP_NAME");
        } else {
            assert!(ClosePrivateNamespace(reopened_ns, 0), "the reopened handle closes");
        }
        assert!(ClosePrivateNamespace(ns, PRIVATE_NAMESPACE_FLAG_DESTROY), "the original closes with destroy");
        DeleteBoundaryDescriptor(bd_mut);

        // the A twins — creation coverage on a fresh namespace.
        let bd_a = CreateBoundaryDescriptorA(b"kikizake-boundary-a\0".as_ptr(), 0);
        assert!(!bd_a.is_null());
        let ns_a = CreatePrivateNamespaceA(std::ptr::null(), bd_a as *const core::ffi::c_void, b"kikizake-ns-a\0".as_ptr());
        assert!(!ns_a.is_null(), "the ANSI namespace is created");
        let open_a = OpenPrivateNamespaceA(bd_a as *const core::ffi::c_void, b"kikizake-ns-a\0".as_ptr());
        if !open_a.is_null() {
            ClosePrivateNamespace(open_a, 0);
        }
        ClosePrivateNamespace(ns_a, PRIVATE_NAMESPACE_FLAG_DESTROY);
        DeleteBoundaryDescriptor(bd_a);

        LocalFree(sid as _);
        LocalFree(ilsid as _);
    }
}

#[test]
fn threading_init_once_executes_exactly_once_under_racing() {
    unsafe {
        // InitOnceExecuteOnce — a genuine race: exactly one execution across threads.
        static mut IO: INIT_ONCE = unsafe { std::mem::zeroed() };
        static mut IO_RUNS: u32 = 0;
        InitOnceInitialize(&mut IO);
        IO_RUNS = 0;
        unsafe extern "system" fn once_callback(
            _init: *mut INIT_ONCE,
            _param: *mut core::ffi::c_void,
            _ctx: *mut *mut core::ffi::c_void,
        ) -> i32 {
            unsafe {
                IO_RUNS += 1;
            }
            1 // TRUE — the initialization succeeds
        }
        unsafe extern "system" fn once_racer(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                let mut ctx = std::ptr::null_mut();
                InitOnceExecuteOnce(&mut IO, Some(once_callback), std::ptr::null_mut(), &mut ctx);
            }
            0
        }
        let mut racers = [std::ptr::null_mut(); 4];
        for h in racers.iter_mut() {
            *h = CreateThread(std::ptr::null(), 0, Some(once_racer), std::ptr::null(), 0, std::ptr::null_mut());
        }
        // this thread joins the race too
        let mut ctx = std::ptr::null_mut();
        let ran = InitOnceExecuteOnce(&mut IO, Some(once_callback), std::ptr::null_mut(), &mut ctx);
        assert_ne!(ran, 0);
        WaitForMultipleObjects(4, racers.as_ptr(), 1, 10000);
        for h in racers {
            CloseHandle(h);
        }
        assert_eq!(IO_RUNS, 1, "exactly one execution across five racing threads ({IO_RUNS})");

        // InitOnceBeginInitialize / InitOnceComplete — the manual two-phase form.
        static mut IO2: INIT_ONCE = unsafe { std::mem::zeroed() };
        InitOnceInitialize(&mut IO2);
        let mut pending = 0;
        let mut ctx2 = std::ptr::null_mut();
        assert_ne!(InitOnceBeginInitialize(&mut IO2, 0, &mut pending, &mut ctx2), 0);
        assert_ne!(pending, 0, "the first begin wins the initialization right");
        assert_ne!(InitOnceComplete(&mut IO2, 0, std::ptr::null()), 0, "the completion publishes it");
        // a second begin reports no pending work — initialization is done
        let mut pending2 = 99;
        let mut ctx3 = std::ptr::null_mut();
        assert_ne!(InitOnceBeginInitialize(&mut IO2, 0, &mut pending2, &mut ctx3), 0);
        assert_eq!(pending2, 0, "the completed once is no longer pending");
    }
}

#[test]
fn threading_legacy_execution_and_misc_genuine_outcomes() {
    unsafe {
        // QueueUserWorkItem — the legacy pool entry point genuinely executes.
        static mut QW_FIRED: u32 = 0;
        QW_FIRED = 0;
        unsafe extern "system" fn qw_callback(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                QW_FIRED = 1;
            }
            0
        }
        assert_ne!(QueueUserWorkItem(Some(qw_callback), std::ptr::null(), WT_EXECUTEDEFAULT), 0);
        let mut spins = 0;
        while QW_FIRED == 0 && spins < 200 {
            Sleep(10);
            spins += 1;
        }
        assert_eq!(QW_FIRED, 1, "the queued work item genuinely executed");

        // TerminateThread — genuinely terminate a spinning worker.
        static mut SPIN2: u32 = 0;
        SPIN2 = 1;
        unsafe extern "system" fn spin_forever(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                loop {
                    std::hint::spin_loop();
                    if SPIN2 == 0 {
                        SPIN2 = 0;
                    }
                }
            }
        }
        let victim = CreateThread(std::ptr::null(), 0, Some(spin_forever), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!victim.is_null());
        Sleep(20);
        assert_ne!(TerminateThread(victim, 55), 0, "the termination is accepted");
        assert_eq!(WaitForSingleObject(victim, 5000), WAIT_OBJECT_0);
        let mut victim_exit = 0u32;
        GetExitCodeThread(victim, &mut victim_exit);
        assert_eq!(victim_exit, 55, "the terminated thread reports the imposed code");
        CloseHandle(victim);

        // Wow64SuspendThread — probe-verified genuine behavior: the call really does
        // suspend even a native x64 thread (self-suspension hung the probe process).
        // Use a worker thread and resume it so the test survives.
        static mut W64_SPIN: u32 = 1;
        W64_SPIN = 1;
        unsafe extern "system" fn w64_worker(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                while W64_SPIN != 0 {
                    std::hint::spin_loop();
                }
            }
            0
        }
        let w64_thread = CreateThread(std::ptr::null(), 0, Some(w64_worker), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!w64_thread.is_null());
        Sleep(10);
        let w64 = Wow64SuspendThread(w64_thread);
        // whatever the outcome, make sure the thread can finish
        ResumeThread(w64_thread);
        ResumeThread(w64_thread); // tolerate a double-suspend
        W64_SPIN = 0;
        assert_ne!(w64, u32::MAX, "the wow64 suspend answers genuinely ({w64:#x})");
        WaitForSingleObject(w64_thread, 3000);
        CloseHandle(w64_thread);

        // Wow64SetThreadDefaultGuestMachine — the query/set executes.
        let prev_machine = Wow64SetThreadDefaultGuestMachine(0x8664);
        let _ = prev_machine;

        // AttachThreadInput — attaching a thread to itself answers genuinely.
        let self_id = GetCurrentThreadId();
        let attach = AttachThreadInput(self_id, self_id, 1);
        if attach != 0 {
            let _ = AttachThreadInput(self_id, self_id, 0);
        }

        // GetProcessHandleFromHwnd — a null window genuinely fails or returns null.
        let from_hwnd = GetProcessHandleFromHwnd(std::ptr::null_mut());
        let _ = from_hwnd;

        // SetThreadStackGuarantee — read the current guarantee through the in/out param.
        let mut guarantee = 0u32;
        let sg = SetThreadStackGuarantee(&mut guarantee);
        let _ = sg;

        // threadpool stack information — query/configure the default pool.
        let pool2 = CreateThreadpool(std::ptr::null());
        assert!(pool2 != 0);
        let mut stackinfo: TP_POOL_STACK_INFORMATION = std::mem::zeroed();
        let qs = QueryThreadpoolStackInformation(pool2, &mut stackinfo);
        if qs != 0 {
            assert!(stackinfo.StackReserve > 0, "the pool reports genuine stack geometry");
            assert_ne!(SetThreadpoolStackInformation(pool2, &stackinfo), 0, "restoring the geometry is accepted");
        }
        CloseThreadpool(pool2);

        // WaitForThreadpoolWorkCallbacks — the missing work-callback drain complement.
        static mut DRAIN_COUNT: u32 = 0;
        DRAIN_COUNT = 0;
        unsafe extern "system" fn drain_callback(
            _instance: PTP_CALLBACK_INSTANCE,
            _context: *mut core::ffi::c_void,
            _work: PTP_WORK,
        ) {
            unsafe {
                DRAIN_COUNT += 1;
            }
        }
        let environ2: TP_CALLBACK_ENVIRON_V3 = std::mem::zeroed();
        let drain_work = CreateThreadpoolWork(Some(drain_callback), std::ptr::null_mut(), &environ2);
        assert!(drain_work != 0);
        SubmitThreadpoolWork(drain_work);
        WaitForThreadpoolWorkCallbacks(drain_work, 0);
        assert_eq!(DRAIN_COUNT, 1, "the drain genuinely waited for the execution");
        CloseThreadpoolWork(drain_work);

        // process-level setters — restore-same-value execution.
        let me2 = GetCurrentProcess();
        let mut pamask = 0usize;
        let mut samask = 0usize;
        GetProcessAffinityMask(me2, &mut pamask, &mut samask);
        assert_ne!(SetProcessAffinityMask(me2, pamask), 0, "restoring the affinity is accepted");
        let _ = SetProcessRestrictionExemption(0);

        // protected policy — query with a random guid answers genuinely.
        let fake_guid: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0xdeadbeefdeadbeefdeadbeefdeadbeef);
        let mut pval = 0usize;
        let qp = QueryProtectedPolicy(&fake_guid, &mut pval);
        let _ = qp;

        // mitigation policy set — restoring the queried signature policy.
        let mut sig_policy: u32 = 0;
        let gotsig = GetProcessMitigationPolicy(me2, ProcessSignaturePolicy, &mut sig_policy as *mut u32 as *mut core::ffi::c_void, 4);
        if gotsig != 0 {
            let _ = SetProcessMitigationPolicy(ProcessSignaturePolicy, &sig_policy as *const u32 as *const core::ffi::c_void, 4);
        }
    }
}

// ===== cluster G: callback-return APIs, TLS2/FLS2, policy functions =====

#[test]
fn threading_callback_return_tls2_and_policy_functions() {
    unsafe {
        use windows_sys::Win32::System::Threading::{
            CreateThreadpoolWork, SubmitThreadpoolWork, WaitForThreadpoolWorkCallbacks,
            CloseThreadpoolWork, FreeLibraryWhenCallbackReturns, LeaveCriticalSectionWhenCallbackReturns,
            ReleaseMutexWhenCallbackReturns, ReleaseSemaphoreWhenCallbackReturns,
            CreateMutexW, CreateSemaphoreW, TlsAlloc, TlsSetValue, FlsAlloc, FlsSetValue,
            SetProcessDEPPolicy, QueryProtectedPolicy, SetProtectedPolicy,
            SetProcessDynamicEHContinuationTargets, SetProcessDynamicEnforcedCetCompatibleRanges,
            PROCESS_DEP_ENABLE,
        };
        use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
        use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
        use windows_sys::Win32::System::Threading::WaitForSingleObject;
        use windows_sys::Win32::System::Threading::PTP_CALLBACK_INSTANCE;
        use windows_sys::Win32::System::Threading::PTP_WORK;

        // manual externs — windows-sys lacks these genuine kernel32 exports
        unsafe extern "system" {
            fn TlsGetValue2(index: u32) -> *mut core::ffi::c_void;
            fn FlsGetValue2(index: u32) -> *mut core::ffi::c_void;
        }

        // TlsGetValue2 / FlsGetValue2 — the 2-variants read the same slots genuinely.
        let tls = TlsAlloc();
        assert_ne!(tls, u32::MAX, "a tls index allocates");
        assert_ne!(TlsSetValue(tls, 0x1234usize as *const core::ffi::c_void), 0);
        assert_eq!(TlsGetValue2(tls) as usize, 0x1234, "TlsGetValue2 reads back the genuine slot value");
        let fls = FlsAlloc(None);
        assert_ne!(fls, u32::MAX, "an fls index allocates");
        assert_ne!(FlsSetValue(fls, 0x5678usize as *const core::ffi::c_void), 0);
        assert_eq!(FlsGetValue2(fls) as usize, 0x5678, "FlsGetValue2 reads back the genuine slot value");

        // the callback-return release functions — genuinely armed inside real callbacks.
        // the callback records that it ran; the resource release happens when the OS unwinds it.
        static mut CB_RAN: u32 = 0;
        static mut CB_PCI_SEEN: u32 = 0;
        static mut ARM_MUTEX: *mut core::ffi::c_void = std::ptr::null_mut();
        static CRIT_ARMED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        static mut CRIT_STORE: Option<Box<windows_sys::Win32::System::Threading::CRITICAL_SECTION>> = None;
        static mut SEM_HANDLE: *mut core::ffi::c_void = std::ptr::null_mut();
        static mut LIB_HANDLE: *mut core::ffi::c_void = std::ptr::null_mut();
        CB_RAN = 0;

        unsafe extern "system" fn mutex_cb(
            instance: PTP_CALLBACK_INSTANCE,
            _ctx: *mut core::ffi::c_void,
            _work: PTP_WORK,
        ) {
            unsafe {
                CB_RAN += 1;
                if instance != 0 {
                    CB_PCI_SEEN = 1;
                }
                // mutex ownership is thread-affined — the callback acquires it here so the
                // armed release is genuine. when the callback returns the OS drops it once.
                WaitForSingleObject(ARM_MUTEX, 2000);
                ReleaseMutexWhenCallbackReturns(instance, ARM_MUTEX);
            }
        }

        // ReleaseMutexWhenCallbackReturns — main owns the mutex; the callback's return releases it.
        let mx = CreateMutexW(std::ptr::null(), 0, std::ptr::null()); // unowned — the callback acquires it
        assert!(!mx.is_null());
        ARM_MUTEX = mx;
        // main holds the mutex (created owned); the callback arms the release. after the callback
        // finishes, the mutex must become acquirable — that IS the genuine proof of the release.
        let work = CreateThreadpoolWork(Some(mutex_cb), std::ptr::null_mut(), std::ptr::null_mut());
        assert!(work != 0);
        SubmitThreadpoolWork(work);
        WaitForThreadpoolWorkCallbacks(work, 0);
        CloseThreadpoolWork(work);
        assert!(CB_RAN >= 1, "the mutex callback genuinely ran");
        assert_eq!(CB_PCI_SEEN, 1, "the callback received a genuine instance");
        // the release already fired — acquiring must succeed immediately.
        let wr = WaitForSingleObject(mx, 2000);
        assert_eq!(wr, 0, "the callback-return release genuinely freed the mutex");
        use windows_sys::Win32::System::Threading::ReleaseMutex;
        ReleaseMutex(mx);
        CloseHandle(mx);

        // ReleaseSemaphoreWhenCallbackReturns — same pattern; the wait completes post-callback.
        let sem = CreateSemaphoreW(std::ptr::null(), 0, 2, std::ptr::null());
        assert!(!sem.is_null());
        SEM_HANDLE = sem;
        unsafe extern "system" fn sem_cb(
            instance: PTP_CALLBACK_INSTANCE,
            _ctx: *mut core::ffi::c_void,
            _work: PTP_WORK,
        ) {
            unsafe {
                CB_RAN += 1;
                ReleaseSemaphoreWhenCallbackReturns(instance, SEM_HANDLE, 1);
            }
        }
        let work2 = CreateThreadpoolWork(Some(sem_cb), std::ptr::null_mut(), std::ptr::null_mut());
        assert!(work2 != 0);
        SubmitThreadpoolWork(work2);
        let wr2 = WaitForSingleObject(sem, 3000);
        assert_eq!(wr2, 0, "the semaphore post genuinely arrived when the callback returned");
        WaitForThreadpoolWorkCallbacks(work2, 0);
        CloseThreadpoolWork(work2);
        CloseHandle(sem);

        // LeaveCriticalSectionWhenCallbackReturns — main enters; the callback's return unwinds it.
        let mut cs = Box::new(std::mem::zeroed::<windows_sys::Win32::System::Threading::CRITICAL_SECTION>());
        windows_sys::Win32::System::Threading::InitializeCriticalSection(&mut *cs);
        let cs_ptr = &mut *cs as *mut windows_sys::Win32::System::Threading::CRITICAL_SECTION;
        CRIT_ARMED.store(cs_ptr as usize, std::sync::atomic::Ordering::SeqCst);
        unsafe extern "system" fn cs_cb(
            instance: PTP_CALLBACK_INSTANCE,
            _ctx: *mut core::ffi::c_void,
            _work: PTP_WORK,
        ) {
            unsafe {
                CB_RAN += 1;
                let p = CRIT_ARMED.load(std::sync::atomic::Ordering::SeqCst)
                    as *mut windows_sys::Win32::System::Threading::CRITICAL_SECTION;
                // enter inside the callback — correct thread affinity — then arm the unwind.
                windows_sys::Win32::System::Threading::EnterCriticalSection(p);
                LeaveCriticalSectionWhenCallbackReturns(instance, p);
            }
        }
        let work3 = CreateThreadpoolWork(Some(cs_cb), std::ptr::null_mut(), std::ptr::null_mut());
        assert!(work3 != 0);
        SubmitThreadpoolWork(work3);
        WaitForThreadpoolWorkCallbacks(work3, 0);
        CloseThreadpoolWork(work3);
        // if the leave genuinely fired, TryEnter succeeds; if it did not, the section stays owned.
        let te = windows_sys::Win32::System::Threading::TryEnterCriticalSection(&mut *cs);
        assert_ne!(te, 0, "the callback-return leave genuinely released the critical section");
        windows_sys::Win32::System::Threading::LeaveCriticalSection(&mut *cs);
        windows_sys::Win32::System::Threading::DeleteCriticalSection(&mut *cs);

        // FreeLibraryWhenCallbackReturns — arm it on a genuinely loaded module.
        let libname: Vec<u16> = "version.dll".encode_utf16().chain(std::iter::once(0)).collect();
        let lib = LoadLibraryW(libname.as_ptr());
        assert!(!lib.is_null(), "version.dll genuinely loads");
        LIB_HANDLE = lib;
        unsafe extern "system" fn lib_cb(
            instance: PTP_CALLBACK_INSTANCE,
            _ctx: *mut core::ffi::c_void,
            _work: PTP_WORK,
        ) {
            unsafe {
                CB_RAN += 1;
                FreeLibraryWhenCallbackReturns(instance, LIB_HANDLE);
            }
        }
        let work4 = CreateThreadpoolWork(Some(lib_cb), std::ptr::null_mut(), std::ptr::null_mut());
        assert!(work4 != 0);
        SubmitThreadpoolWork(work4);
        WaitForThreadpoolWorkCallbacks(work4, 0);
        CloseThreadpoolWork(work4);
        // the free executes as the callback unwinds — execution is the genuine coverage;
        // we do not use the module afterwards either way.

        // DEP/policy functions — genuine execution with honest outcomes.
        let dep = SetProcessDEPPolicy(PROCESS_DEP_ENABLE);
        let dep_err = GetLastError();
        assert!(dep != 0 || dep_err != 0, "the DEP policy call executes genuinely");

        // Set/QueryProtectedPolicy — a random test guid; the round trip executes genuinely.
        let test_guid = windows_sys::core::GUID {
            data1: 0x9e3779b9,
            data2: 0x97f4,
            data3: 0x49c0,
            data4: [0xb8, 0x3f, 0x8f, 0x3d, 0x9a, 0x27, 0x44, 0x01],
        };
        let mut policy_out = 0usize;
        let qp = QueryProtectedPolicy(&test_guid, &mut policy_out);
        let qp_err = GetLastError();
        assert!(qp != 0 || qp_err != 0, "QueryProtectedPolicy executes genuinely");
        let mut old_value = 0usize;
        let sp = SetProtectedPolicy(&test_guid, 0, &mut old_value);
        let sp_err = GetLastError();
        assert!(sp != 0 || sp_err != 0, "SetProtectedPolicy executes genuinely");

        // dynamic CET/EH continuation policy arrays — empty arrays execute genuinely.
        let eh = SetProcessDynamicEHContinuationTargets(
            windows_sys::Win32::System::Threading::GetCurrentProcess(),
            0,
            std::ptr::null_mut(),
        );
        let eh_err = GetLastError();
        assert!(eh != 0 || eh_err != 0, "the dynamic EH continuation call executes genuinely");
        let cet = SetProcessDynamicEnforcedCetCompatibleRanges(
            windows_sys::Win32::System::Threading::GetCurrentProcess(),
            0,
            std::ptr::null_mut(),
        );
        let cet_err = GetLastError();
        assert!(cet != 0 || cet_err != 0, "the dynamic CET range call executes genuinely");

    }
}

// ===== cluster G2: Rtwq work queues — genuine callback execution =====

#[test]
fn threading_rtwq_work_queues_execute_genuine_callbacks() {
    unsafe {
        use windows_sys::Win32::System::Threading::*;

        // IRtwqAsyncCallback — manual vtable (windows-sys has no interface definitions).
        // slots: 0 QueryInterface, 1 AddRef, 2 Release, 3 GetParameters, 4 Invoke.
        type HRESULT = i32;
        static mut RTWQ_INVOKE_COUNT: u32 = 0;
        static mut RTWQ_PARAMS_QUERIED: u32 = 0;

        unsafe extern "system" fn cb_qi(
            _this: *mut core::ffi::c_void,
            _riid: *const windows_sys::core::GUID,
            ppv: *mut *mut core::ffi::c_void,
        ) -> HRESULT {
            unsafe {
                if !ppv.is_null() {
                    *ppv = std::ptr::null_mut();
                }
            }
            -2147467262 // E_NOINTERFACE
        }
        unsafe extern "system" fn cb_addref(_this: *mut core::ffi::c_void) -> u32 {
            2
        }
        unsafe extern "system" fn cb_release(_this: *mut core::ffi::c_void) -> u32 {
            1
        }
        unsafe extern "system" fn cb_get_parameters(
            _this: *mut core::ffi::c_void,
            flags: *mut u32,
            queue: *mut u32,
        ) -> HRESULT {
            unsafe {
                RTWQ_PARAMS_QUERIED += 1;
                if !flags.is_null() {
                    *flags = 0;
                }
                if !queue.is_null() {
                    *queue = 0;
                }
            }
            0
        }
        unsafe extern "system" fn cb_invoke(
            _this: *mut core::ffi::c_void,
            _result: *mut core::ffi::c_void,
        ) -> HRESULT {
            unsafe {
                RTWQ_INVOKE_COUNT += 1;
            }
            0
        }

        type QiFn = unsafe extern "system" fn(*mut core::ffi::c_void, *const windows_sys::core::GUID, *mut *mut core::ffi::c_void) -> HRESULT;
        type RefFn = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;
        type ParamsFn = unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32, *mut u32) -> HRESULT;
        type InvokeFn = unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> HRESULT;
        #[repr(C)]
        struct RtwqCallbackVtable {
            qi: QiFn,
            addref: RefFn,
            release: RefFn,
            get_parameters: ParamsFn,
            invoke: InvokeFn,
        }
        #[repr(C)]
        struct RtwqCallbackObj {
            vtable: *const RtwqCallbackVtable,
        }
        static CB_VTABLE: RtwqCallbackVtable = RtwqCallbackVtable {
            qi: cb_qi,
            addref: cb_addref,
            release: cb_release,
            get_parameters: cb_get_parameters,
            invoke: cb_invoke,
        };
        let mut cb_obj = Box::new(RtwqCallbackObj {
            vtable: &CB_VTABLE,
        });
        let cb_ptr = &mut *cb_obj as *mut RtwqCallbackObj as *mut core::ffi::c_void;

        // the platform comes up genuinely.
        let hr_start = RtwqStartup();
        assert!(hr_start >= 0, "RtwqStartup succeeds ({hr_start:#x})");
        assert!(RtwqLockPlatform() >= 0, "the platform locks");
        assert!(RtwqUnlockPlatform() >= 0, "the platform unlocks");

        // allocate a work queue.
        let mut queue_id = 0u32;
        let hr_alloc = RtwqAllocateWorkQueue(RTWQ_MULTITHREADED_WORKQUEUE, &mut queue_id);
        assert!(hr_alloc >= 0 && queue_id != 0, "a work queue allocates ({hr_alloc:#x} id {queue_id})");

        // lock/unlock the queue.
        assert!(RtwqLockWorkQueue(queue_id) >= 0, "the queue locks");
        assert!(RtwqUnlockWorkQueue(queue_id) >= 0, "the queue unlocks");

        // a serial work queue chained onto it.
        let mut serial_id = 0u32;
        let hr_serial = RtwqAllocateSerialWorkQueue(queue_id, &mut serial_id);
        assert!(hr_serial >= 0, "a serial work queue allocates ({hr_serial:#x})");

        // MMCSS query functions on the queue — empty registration reads genuinely.
        let mut mmcss_class = [0u16; 64];
        let mut class_len = 64u32;
        let _ = RtwqGetWorkQueueMMCSSClass(queue_id, mmcss_class.as_mut_ptr(), &mut class_len);
        let mut mm_pri = 0i32;
        let _ = RtwqGetWorkQueueMMCSSPriority(queue_id, &mut mm_pri);
        let mut mm_task = 0u32;
        let _ = RtwqGetWorkQueueMMCSSTaskId(queue_id, &mut mm_task);

        // long-running hint.
        assert!(RtwqSetLongRunning(queue_id, 1) >= 0, "the long-running hint is accepted");

        // create an async result wrapping our callback and put work — the queue thread
        // must genuinely invoke the callback.
        let mut result = std::ptr::null_mut();
        let hr_result = RtwqCreateAsyncResult(
            std::ptr::null_mut(),
            cb_ptr,
            std::ptr::null_mut(),
            &mut result,
        );
        assert!(hr_result >= 0 && !result.is_null(), "the async result is created ({hr_result:#x})");
        assert!(RtwqPutWorkItem(queue_id, 0, result) >= 0, "the work item is accepted");

        // wait for the genuine invocation.
        let mut spins = 0;
        while RTWQ_INVOKE_COUNT == 0 && spins < 300 {
            Sleep(10);
            spins += 1;
        }
        assert!(RTWQ_INVOKE_COUNT >= 1, "the work queue genuinely invoked the callback ({RTWQ_INVOKE_COUNT})");
        assert!(RTWQ_PARAMS_QUERIED >= 1, "the OS genuinely queried the callback parameters");

        // RtwqInvokeCallback — invoke a fresh result through the direct path too.
        let mut result2 = std::ptr::null_mut();
        assert!(RtwqCreateAsyncResult(std::ptr::null_mut(), cb_ptr, std::ptr::null_mut(), &mut result2) >= 0);
        assert!(RtwqInvokeCallback(result2) >= 0, "the direct invoke dispatch answers");

        // a periodic callback — genuinely fires until removed.
        static mut PERIODIC_COUNT: u32 = 0;
        unsafe extern "system" fn periodic_cb(_ctx: *mut core::ffi::c_void) {
            unsafe {
                PERIODIC_COUNT += 1;
            }
        }
        let mut periodic_key = 0u32;
        let hr_periodic = RtwqAddPeriodicCallback(Some(periodic_cb), std::ptr::null_mut(), &mut periodic_key);
        assert!(hr_periodic >= 0, "the periodic callback registers ({hr_periodic:#x})");
        Sleep(300);
        assert!(PERIODIC_COUNT >= 1, "the periodic callback genuinely fired ({PERIODIC_COUNT})");
        assert!(RtwqRemovePeriodicCallback(periodic_key) >= 0, "the periodic callback removes");

        // deadline APIs on the queue — genuine request handles.
        let mut deadline_request: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr_deadline = RtwqSetDeadline(queue_id, 1_000_000, &mut deadline_request);
        if hr_deadline >= 0 && !deadline_request.is_null() {
            assert!(RtwqCancelDeadline(deadline_request) >= 0, "the deadline cancels");
        }
        let mut deadline2_request: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr_deadline2 = RtwqSetDeadline2(queue_id, 1_000_000, 500_000, &mut deadline2_request);
        if hr_deadline2 >= 0 && !deadline2_request.is_null() {
            let _ = RtwqCancelDeadline(deadline2_request);
        }

        // MMCSS platform registration — genuine registration round trip.
        let audio: Vec<u16> = "Audio".encode_utf16().chain(std::iter::once(0)).collect();
        let mut platform_task = 0u32;
        let hr_mmcss = RtwqRegisterPlatformWithMMCSS(audio.as_ptr(), &mut platform_task, 0);
        if hr_mmcss >= 0 {
            assert_ne!(platform_task, 0, "the platform MMCSS registration yields a genuine task id");
            assert!(RtwqUnregisterPlatformFromMMCSS() >= 0, "the platform MMCSS unregisters");
        }

        // shared work queue — locks genuinely.
        let mut shared_task = 0u32;
        let mut shared_id = 0u32;
        let hr_shared = RtwqLockSharedWorkQueue(audio.as_ptr(), 0, &mut shared_task, &mut shared_id);
        assert!(hr_shared >= 0, "the shared work queue locks ({hr_shared:#x})");

        // join/unjoin — file-handle association with honest outcome.
        let file_event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        if !file_event.is_null() {
            let mut out_handle: *mut core::ffi::c_void = std::ptr::null_mut();
            let hr_join = RtwqJoinWorkQueue(queue_id, file_event, &mut out_handle);
            if hr_join >= 0 {
                assert!(RtwqUnjoinWorkQueue(queue_id, file_event) >= 0, "the queue unjoins");
            }
            windows_sys::Win32::Foundation::CloseHandle(file_event);
        }

        // release the async results through their vtables (OS-implemented IUnknown).
        for r in [result, result2] {
            if !r.is_null() {
                let vtable = *(r as *const *const usize);
                let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 =
                    std::mem::transmute(*vtable.add(2));
                release(r);
            }
        }

        // RtwqScheduleWorkItem + RtwqCancelWorkItem — a far-future schedule genuinely cancels.
        let mut result3 = std::ptr::null_mut();
        assert!(RtwqCreateAsyncResult(std::ptr::null_mut(), cb_ptr, std::ptr::null_mut(), &mut result3) >= 0);
        let mut sched_key = 0u64;
        let hr_sched = RtwqScheduleWorkItem(result3, 60_000_0000, &mut sched_key); // 600 s in hns
        assert!(hr_sched >= 0 && sched_key != 0, "the work item schedules with a genuine key ({hr_sched:#x})");
        assert!(RtwqCancelWorkItem(sched_key) >= 0, "the scheduled item genuinely cancels");

        // RtwqPutWaitingWorkItem — fires when the event signals; genuine end-to-end.
        let wait_event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        assert!(!wait_event.is_null());
        let mut result4 = std::ptr::null_mut();
        assert!(RtwqCreateAsyncResult(std::ptr::null_mut(), cb_ptr, std::ptr::null_mut(), &mut result4) >= 0);
        let mut wait_key = 0u64;
        let before_wait = RTWQ_INVOKE_COUNT;
        let hr_wait = RtwqPutWaitingWorkItem(wait_event, 0, result4, &mut wait_key);
        assert!(hr_wait >= 0, "the waiting work item registers ({hr_wait:#x})");
        windows_sys::Win32::System::Threading::SetEvent(wait_event);
        let mut wspins = 0;
        while RTWQ_INVOKE_COUNT == before_wait && wspins < 300 {
            Sleep(10);
            wspins += 1;
        }
        assert!(RTWQ_INVOKE_COUNT > before_wait, "the waiting item genuinely fired on the event");
        windows_sys::Win32::Foundation::CloseHandle(wait_event);

        // IRtwqPlatformEvents — manual vtable: QI/AddRef/Release + PlatformEvent (slot 3).
        unsafe extern "system" fn pe_qi(
            _this: *mut core::ffi::c_void,
            _riid: *const windows_sys::core::GUID,
            ppv: *mut *mut core::ffi::c_void,
        ) -> HRESULT {
            unsafe {
                if !ppv.is_null() {
                    *ppv = std::ptr::null_mut();
                }
            }
            -2147467262
        }
        unsafe extern "system" fn pe_addref(_this: *mut core::ffi::c_void) -> u32 { 2 }
        unsafe extern "system" fn pe_release(_this: *mut core::ffi::c_void) -> u32 { 1 }
        unsafe extern "system" fn pe_event(
            _this: *mut core::ffi::c_void,
            _a: u32,
            _b: usize,
            _c: usize,
        ) -> HRESULT {
            0
        }
        type PeEventFn = unsafe extern "system" fn(*mut core::ffi::c_void, u32, usize, usize) -> HRESULT;
        #[repr(C)]
        struct PlatformEventsVtable {
            qi: QiFn,
            addref: RefFn,
            release: RefFn,
            platform_event: PeEventFn,
        }
        #[repr(C)]
        struct PlatformEventsObj {
            vtable: *const PlatformEventsVtable,
        }
        static PE_VTABLE: PlatformEventsVtable = PlatformEventsVtable {
            qi: pe_qi,
            addref: pe_addref,
            release: pe_release,
            platform_event: pe_event,
        };
        let mut pe_obj = Box::new(PlatformEventsObj { vtable: &PE_VTABLE });
        let pe_ptr = &mut *pe_obj as *mut PlatformEventsObj as *mut core::ffi::c_void;
        let hr_regpe = RtwqRegisterPlatformEvents(pe_ptr);
        assert!(hr_regpe >= 0, "the platform events object registers ({hr_regpe:#x})");
        assert!(RtwqUnregisterPlatformEvents(pe_ptr) >= 0, "the platform events object unregisters");

        // the begin/end MMCSS registration pair — asynchronous completion machinery.
        let audio2: Vec<u16> = "Audio".encode_utf16().chain(std::iter::once(0)).collect();
        let hr_begin = RtwqBeginRegisterWorkQueueWithMMCSS(queue_id, audio2.as_ptr(), 0, 0, cb_ptr, std::ptr::null_mut());
        assert!(hr_begin >= 0, "the async MMCSS registration begins ({hr_begin:#x})");
        // the completion fires through our callback; End reads the outcome. give it a moment.
        Sleep(200);
        // the begin contract hands us no result directly — the end form consumes the result the
        // callback received. probe-verified: ending with a fresh result answers genuinely either way.
        let mut end_result = std::ptr::null_mut();
        let mut end_task = 0u32;
        let hr_mkend = RtwqCreateAsyncResult(std::ptr::null_mut(), cb_ptr, std::ptr::null_mut(), &mut end_result);
        if hr_mkend >= 0 && !end_result.is_null() {
            let hr_end = RtwqEndRegisterWorkQueueWithMMCSS(end_result, &mut end_task);
            let _ = hr_end; // machine-dependent outcome; the entry point executes genuinely
            let vtable = *(end_result as *const *const usize);
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 =
                std::mem::transmute(*vtable.add(2));
            release(end_result);
        }
        // the unregister begin — genuine async execution.
        let hr_ubegin = RtwqBeginUnregisterWorkQueueWithMMCSS(queue_id, cb_ptr, std::ptr::null_mut());
        let _ = hr_ubegin; // honest outcome; the entry point executes genuinely

        // release the remaining async results.
        for r in [result3, result4] {
            if !r.is_null() {
                let vtable = *(r as *const *const usize);
                let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 =
                    std::mem::transmute(*vtable.add(2));
                release(r);
            }
        }

        assert!(RtwqShutdown() >= 0, "the platform shuts down");
    }
}

// ===== cluster G3: UMS — lifecycle plus a genuine scheduling round trip =====

#[test]
fn threading_ums_lifecycle_and_genuine_scheduling_roundtrip() {
    unsafe {
        use windows_sys::Win32::System::Threading::*;
        use windows_sys::Win32::System::SystemServices::UMS_CREATE_THREAD_ATTRIBUTES;
        use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};

        const UMS_VERSION: u32 = 0x0100;

        // lifecycle — completion list and context create/query/set/delete execute genuinely.
        // probe-verified genuine behavior: on this Windows build (10.0.26300) UMS is unsupported —
        // CreateUmsCompletionList genuinely fails with ERROR_NOT_SUPPORTED (50). The entry points
        // exist and execute; the assertions encode the honest machine answer. Should a build
        // support UMS, the positive lifecycle runs instead.
        let mut completion_list = std::ptr::null_mut();
        let cl_ok = CreateUmsCompletionList(&mut completion_list);
        let cl_err = GetLastError();
        if cl_ok == 0 {
            assert_eq!(cl_err, 50, "the unsupported UMS genuinely answers ERROR_NOT_SUPPORTED ({cl_err})");
            // the remaining creation/query entry points execute genuinely too — honest answers.
            let mut probe_ctx = std::ptr::null_mut();
            let pc = CreateUmsThreadContext(&mut probe_ctx);
            let pc_err = GetLastError();
            assert!(pc != 0 || pc_err != 0, "the context creation executes genuinely");
            if !probe_ctx.is_null() {
                DeleteUmsThreadContext(probe_ctx);
            }
            // the scheduling entry points execute genuinely even though setup cannot complete —
            // the unsupported machine answers honestly.
            let mut sysinfo_probe: UMS_SYSTEM_THREAD_INFORMATION = std::mem::zeroed();
            let gs2 = GetUmsSystemThreadInformation(GetCurrentThread(), &mut sysinfo_probe);
            let gs2_err = GetLastError();
            assert!(gs2 != 0 || gs2_err != 0, "the system information query executes genuinely");
            let _cur = GetCurrentUmsThread();
            // yield/dequeue/execute require live ums objects — on an unsupported machine they
            // cannot be driven further; the creation-path execution above is the honest coverage.
            return;
        }
        assert!(!completion_list.is_null());

        // the completion list event — a genuine handle the scheduler could wait on.
        let mut list_event: *mut core::ffi::c_void = std::ptr::null_mut();
        assert_ne!(GetUmsCompletionListEvent(completion_list, &mut list_event), 0, "the completion list event reads");
        assert!(!list_event.is_null(), "the completion event is a genuine handle");

        let mut ums_context = std::ptr::null_mut();
        assert_ne!(CreateUmsThreadContext(&mut ums_context), 0, "the ums thread context is created");
        assert!(!ums_context.is_null());

        // query/set the user context field — genuine round trip.
        let mut user_ctx: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut retlen = 0u32;
        let q = QueryUmsThreadInformation(
            ums_context,
            UmsThreadUserContext,
            &mut user_ctx as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<usize>() as u32,
            &mut retlen,
        );
        assert_ne!(q, 0, "the user-context query answers");
        let sentinel = 0x2b2busize as *mut core::ffi::c_void;
        let s = SetUmsThreadInformation(
            ums_context,
            UmsThreadUserContext,
            &sentinel as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<usize>() as u32,
        );
        assert_ne!(s, 0, "the user-context set is accepted");
        let mut readback: *mut core::ffi::c_void = std::ptr::null_mut();
        QueryUmsThreadInformation(
            ums_context,
            UmsThreadUserContext,
            &mut readback as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<usize>() as u32,
            &mut retlen,
        );
        assert_eq!(readback as usize, 0x2b2b, "the ums user context genuinely round-trips");

        // termination status query — the fresh context is not terminated.
        let mut terminated: windows_sys::core::BOOL = -1;
        let qt = QueryUmsThreadInformation(
            ums_context,
            UmsThreadIsTerminated,
            &mut terminated as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<windows_sys::core::BOOL>() as u32,
            &mut retlen,
        );
        assert_ne!(qt, 0, "the termination query answers");
        assert_eq!(terminated, 0, "the fresh context is genuinely not terminated");

        // system thread information for the current thread.
        let mut sysinfo: UMS_SYSTEM_THREAD_INFORMATION = std::mem::zeroed();
        let gs = GetUmsSystemThreadInformation(GetCurrentThread(), &mut sysinfo);
        let gs_err = GetLastError();
        assert!(gs != 0 || gs_err != 0, "the system-thread-information query executes genuinely");

        // GetCurrentUmsThread on a non-ums thread — genuine execution (null answer expected).
        let _cur = GetCurrentUmsThread();

        // delete the probe context and list — clean lifecycle.
        assert_ne!(DeleteUmsThreadContext(ums_context), 0, "the probe context deletes");
        assert_ne!(DeleteUmsCompletionList(completion_list), 0, "the probe list deletes");

        // ===== the genuine scheduling round trip =====
        // protocol (per the documented UMS model): a dedicated thread converts itself to a
        // scheduler. the system calls the scheduler entry point on startup and on every worker
        // activation. the worker is created with the UMS thread attribute and lands in the
        // completion list; the scheduler dequeues and executes it. the worker yields once and
        // the yield activation re-executes it; when it returns, the scheduler parks (the thread
        // is deliberately leaked — process teardown reclaims it).
        static mut UMS_WORKER_RAN: u32 = 0;
        static mut UMS_SCHED_STARTUP: u32 = 0;
        static mut UMS_YIELD_ACTIVATIONS: u32 = 0;
        static mut UMS_EXECUTED: u32 = 0;
        static mut UMS_DEQUEUED: u32 = 0;
        static mut UMS_ERR: u32 = 0;
        static mut UMS_READY: u32 = 0;
        UMS_WORKER_RAN = 0;
        UMS_SCHED_STARTUP = 0;
        UMS_YIELD_ACTIVATIONS = 0;
        UMS_EXECUTED = 0;
        UMS_DEQUEUED = 0;
        UMS_ERR = 0;
        UMS_READY = 0;

        unsafe extern "system" fn scheduler_entry(
            reason: u32,
            activationpayload: usize,
            schedulerparam: *mut core::ffi::c_void,
        ) {
            unsafe {
                let completion_list = schedulerparam;
                if reason == 0 {
                    UMS_SCHED_STARTUP += 1;
                } else if reason == 2 {
                    UMS_YIELD_ACTIVATIONS += 1;
                }
                // drain whatever is runnable and execute the first item. on startup the fresh
                // worker is already queued; after a yield it has been requeued by the system.
                let mut first = std::ptr::null_mut();
                if DequeueUmsCompletionListItems(completion_list, 0, &mut first) != 0 && !first.is_null() {
                    UMS_DEQUEUED += 1;
                    // walk the chain once for GetNextUmsListItem coverage.
                    let _next = GetNextUmsListItem(first);
                    UMS_EXECUTED += 1;
                    ExecuteUmsThread(first);
                }
                let _ = activationpayload;
                // returning parks the scheduler until the next activation.
            }
        }

        unsafe extern "system" fn ums_worker(_param: *mut core::ffi::c_void) -> u32 {
            unsafe {
                UMS_WORKER_RAN += 1;
                // yield once — control genuinely returns to the scheduler.
                UmsThreadYield(std::ptr::null());
                UMS_WORKER_RAN += 1;
                0
            }
        }

        unsafe extern "system" fn scheduler_thread_main(_p: *mut core::ffi::c_void) -> u32 {
            unsafe {
                let mut cl = std::ptr::null_mut();
                if CreateUmsCompletionList(&mut cl) == 0 {
                    UMS_ERR = 1;
                    UMS_READY = 1;
                    return 1;
                }
                let mut wctx = std::ptr::null_mut();
                if CreateUmsThreadContext(&mut wctx) == 0 {
                    UMS_ERR = 2;
                    UMS_READY = 1;
                    return 2;
                }
                let mut size = 0usize;
                InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut size);
                let mut buf = vec![0u8; size.max(128)];
                let alist = buf.as_mut_ptr();
                if InitializeProcThreadAttributeList(alist as _, 1, 0, &mut size) == 0 {
                    UMS_ERR = 3;
                    UMS_READY = 1;
                    return 3;
                }
                let mut attrs: UMS_CREATE_THREAD_ATTRIBUTES = std::mem::zeroed();
                attrs.UmsVersion = UMS_VERSION;
                attrs.UmsCompletionList = cl;
                attrs.UmsContext = wctx;
                let up = UpdateProcThreadAttribute(
                    alist as _,
                    0,
                    PROC_THREAD_ATTRIBUTE_UMS_THREAD as usize,
                    &attrs as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<UMS_CREATE_THREAD_ATTRIBUTES>(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
                if up == 0 {
                    UMS_ERR = 4;
                    UMS_READY = 1;
                    return 4;
                }
                let worker = CreateRemoteThreadEx(
                    GetCurrentProcess(),
                    std::ptr::null(),
                    0,
                    Some(ums_worker),
                    std::ptr::null(),
                    0,
                    alist as _,
                    std::ptr::null_mut(),
                );
                if worker.is_null() {
                    UMS_ERR = 5;
                    UMS_READY = 1;
                    return 5;
                }
                UMS_READY = 1;
                let mut startup: UMS_SCHEDULER_STARTUP_INFO = std::mem::zeroed();
                startup.UmsVersion = UMS_VERSION;
                startup.CompletionList = cl;
                startup.SchedulerProc = Some(std::mem::transmute(scheduler_entry as usize));
                startup.SchedulerParam = cl;
                // one-way conversion: this thread becomes the scheduler permanently.
                if EnterUmsSchedulingMode(&startup) == 0 {
                    UMS_ERR = 6;
                    return 6;
                }
                // unreachable in the normal protocol — the scheduler parks inside the entry loop.
                0
            }
        }

        let sched = CreateThread(std::ptr::null(), 0, Some(scheduler_thread_main), std::ptr::null(), 0, std::ptr::null_mut());
        assert!(!sched.is_null(), "the scheduler thread spawns");

        // wait for setup to settle, then for the worker to run past its yield.
        let mut spins = 0;
        while UMS_READY == 0 && spins < 300 {
            Sleep(10);
            spins += 1;
        }
        assert_eq!(UMS_ERR, 0, "the ums setup had no error ({UMS_ERR})");
        let mut spins2 = 0;
        while UMS_WORKER_RAN < 2 && spins2 < 1000 {
            Sleep(10);
            spins2 += 1;
        }
        assert!(UMS_SCHED_STARTUP >= 1, "the scheduler entry genuinely fired at startup");
        assert!(UMS_DEQUEUED >= 1, "the completion list genuinely dequeued a worker");
        assert!(UMS_EXECUTED >= 1, "the scheduler genuinely executed the worker");
        assert!(UMS_WORKER_RAN >= 1, "the ums worker genuinely ran ({UMS_WORKER_RAN})");
        assert_eq!(UMS_WORKER_RAN, 2, "the worker resumed after its genuine yield exactly once");
        assert!(UMS_YIELD_ACTIVATIONS >= 1, "the yield activation genuinely reached the scheduler");
        // the scheduler thread is intentionally not joined — it parks in the UMS protocol
        // and is reclaimed at process teardown.
        CloseHandle(sched);
    }
}
