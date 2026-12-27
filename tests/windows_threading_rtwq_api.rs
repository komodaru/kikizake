#![cfg(windows)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::System::Threading::*;
use windows_core::{implement, ComObject};
use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, HANDLE as SYS_HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAG_OVERLAPPED, OPEN_EXISTING};
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent};

#[implement(IRtwqAsyncCallback, IRtwqPlatformEvents)]
struct RtwqProbe {
    invocations: AtomicUsize,
    initialization_complete: AtomicUsize,
    shutdown_start: AtomicUsize,
    shutdown_complete: AtomicUsize,
    queue: AtomicU32,
    end_register_on_invoke: bool,
    end_register_status: AtomicI32,
    end_register_task: AtomicU32,
}

impl RtwqProbe {
    fn new(end_register_on_invoke: bool) -> Self {
        Self {
            invocations: AtomicUsize::new(0),
            initialization_complete: AtomicUsize::new(0),
            shutdown_start: AtomicUsize::new(0),
            shutdown_complete: AtomicUsize::new(0),
            queue: AtomicU32::new(0),
            end_register_on_invoke,
            end_register_status: AtomicI32::new(0),
            end_register_task: AtomicU32::new(0),
        }
    }
}

impl IRtwqAsyncCallback_Impl for RtwqProbe_Impl {
    fn GetParameters(&self, pdwflags: *mut u32, pdwqueue: *mut u32) -> windows_core::Result<()> {
        unsafe {
            if !pdwflags.is_null() {
                *pdwflags = 0;
            }
            if !pdwqueue.is_null() {
                *pdwqueue = self.queue.load(Ordering::SeqCst);
            }
        }
        Ok(())
    }

    fn Invoke(
        &self,
        pasyncresult: windows_core::Ref<'_, IRtwqAsyncResult>,
    ) -> windows_core::Result<()> {
        if self.end_register_on_invoke {
            if let Some(result) = pasyncresult.as_ref() {
                match unsafe { RtwqEndRegisterWorkQueueWithMMCSS(result) } {
                    Ok(task) => {
                        self.end_register_task.store(task, Ordering::SeqCst);
                        self.end_register_status.store(1, Ordering::SeqCst);
                    }
                    Err(_) => {
                        self.end_register_status.store(-1, Ordering::SeqCst);
                    }
                }
            } else {
                self.end_register_status.store(-2, Ordering::SeqCst);
            }
        }
        self.invocations.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

impl IRtwqPlatformEvents_Impl for RtwqProbe_Impl {
    fn InitializationComplete(&self) -> windows_core::Result<()> {
        self.initialization_complete.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn ShutdownStart(&self) -> windows_core::Result<()> {
        self.shutdown_start.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn ShutdownComplete(&self) -> windows_core::Result<()> {
        self.shutdown_complete.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

static PERIODIC_CALLBACKS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn periodic_callback(
    _context: windows_core::Ref<'_, windows_core::IUnknown>,
) {
    PERIODIC_CALLBACKS.fetch_add(1, Ordering::SeqCst);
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
        let probe_object = ComObject::new(RtwqProbe::new(false));
        let events = probe_object.cast::<IRtwqPlatformEvents>().unwrap();
        RtwqRegisterPlatformEvents(&events).unwrap();
        RtwqStartup().unwrap();
        RtwqLockPlatform().unwrap();
        RtwqUnlockPlatform().unwrap();

        let audio = audio_class();
        let mut platform_task = 0u32;
        RtwqRegisterPlatformWithMMCSS(windows_core::PCWSTR(audio.as_ptr()), &mut platform_task, 0)
            .unwrap();
        RtwqUnregisterPlatformFromMMCSS().unwrap();

        let queue = RtwqAllocateWorkQueue(RTWQ_STANDARD_WORKQUEUE).unwrap();
        RtwqLockWorkQueue(queue).unwrap();
        RtwqSetLongRunning(queue, true).unwrap();
        RtwqSetLongRunning(queue, false).unwrap();
        let serial_queue = RtwqAllocateSerialWorkQueue(queue).unwrap();
        RtwqUnlockWorkQueue(serial_queue).unwrap();

        probe_object.queue.store(queue, Ordering::SeqCst);
        let callback = probe_object.cast::<IRtwqAsyncCallback>().unwrap();
        let result = RtwqCreateAsyncResult(None, &callback, None).unwrap();

        RtwqPutWorkItem(queue, 0, &result).unwrap();
        wait_for_count(&probe_object.invocations, 1);
        RtwqInvokeCallback(&result).unwrap();
        wait_for_count(&probe_object.invocations, 2);

        let mut key = 0u64;
        RtwqScheduleWorkItem(&result, -100_000_000, Some(&mut key)).unwrap();
        RtwqCancelWorkItem(key).unwrap();

        let event = CreateEventW(ptr::null(), 0, 0, ptr::null());
        assert!(!event.is_null());
        key = 0;
        RtwqPutWaitingWorkItem(
            windows::Win32::Foundation::HANDLE(event),
            0,
            &result,
            Some(&mut key),
        )
        .unwrap();
        assert_ne!(SetEvent(event), 0);
        wait_for_count(&probe_object.invocations, 3);
        assert_ne!(CloseHandle(event), 0);

        let cancel_event = CreateEventW(ptr::null(), 0, 0, ptr::null());
        assert!(!cancel_event.is_null());
        key = 0;
        RtwqPutWaitingWorkItem(
            windows::Win32::Foundation::HANDLE(cancel_event),
            0,
            &result,
            Some(&mut key),
        )
        .unwrap();
        RtwqCancelWorkItem(key).unwrap();
        assert_ne!(CloseHandle(cancel_event), 0);

        PERIODIC_CALLBACKS.store(0, Ordering::SeqCst);
        let mut periodic_key = 0u32;
        RtwqAddPeriodicCallback(Some(periodic_callback), None, Some(&mut periodic_key)).unwrap();
        wait_for_count(&PERIODIC_CALLBACKS, 1);
        RtwqRemovePeriodicCallback(periodic_key).unwrap();

        let deadline = RtwqSetDeadline(queue, 10_000_000).unwrap();
        RtwqCancelDeadline(deadline).unwrap();
        let deadline = RtwqSetDeadline2(queue, 10_000_000, 9_000_000).unwrap();
        RtwqCancelDeadline(deadline).unwrap();

        let path = std::env::temp_dir().join(format!("kikizake-rtwq-{}.txt", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        let wide = wide_path(&path.to_string_lossy());
        let file: SYS_HANDLE = CreateFileW(
            wide.as_ptr(),
            GENERIC_READ,
            0,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            ptr::null_mut(),
        );
        assert_ne!(file, INVALID_HANDLE_VALUE);
        let cookie = RtwqJoinWorkQueue(queue, windows::Win32::Foundation::HANDLE(file)).unwrap();
        RtwqUnjoinWorkQueue(queue, cookie).unwrap();
        assert_ne!(CloseHandle(file), 0);
        std::fs::remove_file(&path).unwrap();

        let mut shared_task = 0u32;
        let mut shared_queue = 0u32;
        RtwqLockSharedWorkQueue(
            windows_core::PCWSTR(audio.as_ptr()),
            0,
            &mut shared_task,
            &mut shared_queue,
        )
        .unwrap();
        let mut class = [0u16; 64];
        let mut class_len = class.len() as u32;
        RtwqGetWorkQueueMMCSSClass(
            shared_queue,
            Some(windows_core::PWSTR(class.as_mut_ptr())),
            &mut class_len,
        )
        .unwrap();
        assert_eq!(String::from_utf16_lossy(&class[..5]), "Audio");
        assert_eq!(
            RtwqGetWorkQueueMMCSSTaskId(shared_queue).unwrap(),
            shared_task
        );
        assert_eq!(RtwqGetWorkQueueMMCSSPriority(shared_queue).unwrap(), 0);
        RtwqUnlockWorkQueue(shared_queue).unwrap();

        let completion_object = ComObject::new(RtwqProbe::new(true));
        completion_object.queue.store(queue, Ordering::SeqCst);
        let completion_callback = completion_object.cast::<IRtwqAsyncCallback>().unwrap();
        RtwqBeginRegisterWorkQueueWithMMCSS(
            queue,
            windows_core::PCWSTR(audio.as_ptr()),
            0,
            0,
            &completion_callback,
            None,
        )
        .unwrap();
        wait_for_count(&completion_object.invocations, 1);
        let end_status = completion_object.end_register_status.load(Ordering::SeqCst);
        assert!(end_status == 1 || end_status == -1);

        let before_unregister = probe_object.invocations.load(Ordering::SeqCst);
        RtwqBeginUnregisterWorkQueueWithMMCSS(queue, &callback, None).unwrap();
        wait_for_count(&probe_object.invocations, before_unregister + 1);

        RtwqUnlockWorkQueue(queue).unwrap();
        RtwqUnlockWorkQueue(queue).unwrap();
        RtwqUnregisterPlatformEvents(&events).unwrap();
        RtwqShutdown().unwrap();
    }
}
