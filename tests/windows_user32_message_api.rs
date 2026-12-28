#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_TAB;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn make_window() -> (windows_sys::Win32::Foundation::HWND, Vec<u16>) {
    unsafe {
        static CLASS_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let seq = CLASS_SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let class = wide_string(&format!("kikizake-msg-{}-{}", std::process::id(), seq));
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(DefWindowProcW);
        wc.lpszClassName = class.as_ptr();
        assert_ne!(RegisterClassExW(&wc), 0);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            ptr::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            100,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!hwnd.is_null());
        (hwnd, class)
    }
}

const WM_TEST_CUSTOM: u32 = WM_USER + 440;

#[test]
fn post_peek_dispatch_roundtrip_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        // post a custom message to our own window and observe it through the queue
        assert_ne!(
            PostMessageW(hwnd, WM_TEST_CUSTOM, 111, 222),
            0,
            "PostMessageW failed"
        );
        assert_ne!(
            PostMessageA(hwnd, WM_TEST_CUSTOM, 333, 444),
            0,
            "PostMessageA failed"
        );

        let qstatus = GetQueueStatus(QS_POSTMESSAGE);
        eprintln!("GetQueueStatus {qstatus:#x}");
        eprintln!("GetInputState {}", GetInputState());

        let mut msg: MSG = std::mem::zeroed();
        assert_ne!(
            PeekMessageW(&mut msg, hwnd, WM_TEST_CUSTOM, WM_TEST_CUSTOM, PM_REMOVE),
            0,
            "PeekMessageW finds the post"
        );
        assert_eq!(msg.message, WM_TEST_CUSTOM);
        assert_eq!(msg.wParam, 111);
        assert_eq!(msg.lParam, 222);
        eprintln!("GetMessageTime {}", GetMessageTime());
        eprintln!("GetMessagePos {:#x}", GetMessagePos());
        eprintln!("GetMessageExtraInfo {:#x}", GetMessageExtraInfo());
        eprintln!("SetMessageExtraInfo {}", SetMessageExtraInfo(0));

        let translated = TranslateMessage(&msg);
        eprintln!("TranslateMessage result {translated}");
        let disp = DispatchMessageW(&msg);
        eprintln!("DispatchMessageW result {disp}");
        let disp_a = DispatchMessageA(&msg);
        eprintln!("DispatchMessageA result {disp_a}");

        // consume the ANSI twin post
        let mut msg2: MSG = std::mem::zeroed();
        assert_ne!(
            PeekMessageA(&mut msg2, hwnd, WM_TEST_CUSTOM, WM_TEST_CUSTOM, PM_REMOVE),
            0,
            "PeekMessageA finds second post"
        );
        assert_eq!(msg2.wParam, 333);

        // GetMessage after posting - guaranteed non-blocking
        assert_ne!(PostMessageW(hwnd, WM_TEST_CUSTOM, 555, 666), 0);
        let mut msg3: MSG = std::mem::zeroed();
        let gm = GetMessageW(&mut msg3, hwnd, WM_TEST_CUSTOM, WM_TEST_CUSTOM);
        eprintln!("GetMessageW result {gm} msg {:#x}", msg3.message);
        assert_eq!(msg3.message, WM_TEST_CUSTOM);
        assert_ne!(PostMessageW(hwnd, WM_TEST_CUSTOM, 777, 888), 0);
        let mut msg4: MSG = std::mem::zeroed();
        let gm_a = GetMessageA(&mut msg4, hwnd, WM_TEST_CUSTOM, WM_TEST_CUSTOM);
        eprintln!("GetMessageA result {gm_a}");
        assert_eq!(msg4.message, WM_TEST_CUSTOM);

        // WaitMessage - a message is already queued so it returns immediately
        assert_ne!(PostMessageW(hwnd, WM_TEST_CUSTOM, 0, 0), 0);
        eprintln!("WaitMessage result {}", WaitMessage());
        let mut msg5: MSG = std::mem::zeroed();
        PeekMessageW(&mut msg5, hwnd, WM_TEST_CUSTOM, WM_TEST_CUSTOM, PM_REMOVE);

        // PostQuitMessage then consume WM_QUIT
        PostQuitMessage(7);
        let mut msgq: MSG = std::mem::zeroed();
        let mut got_quit = 1;
        for _ in 0..100 {
            got_quit = GetMessageW(&mut msgq, ptr::null_mut(), 0, 0);
            if got_quit == 0 {
                break;
            }
        }
        assert_eq!(got_quit, 0, "GetMessage returns 0 for WM_QUIT");
        assert_eq!(msgq.message, WM_QUIT);
        assert_eq!(msgq.wParam, 7);

        // thread messages
        let tid = windows_sys::Win32::System::Threading::GetCurrentThreadId();
        assert_ne!(
            PostThreadMessageW(tid, WM_TEST_CUSTOM, 42, 0),
            0,
            "PostThreadMessageW failed"
        );
        assert_ne!(
            PostThreadMessageA(tid, WM_TEST_CUSTOM, 43, 0),
            0,
            "PostThreadMessageA failed"
        );
        let mut tmsg: MSG = std::mem::zeroed();
        assert_ne!(
            PeekMessageW(
                &mut tmsg,
                ptr::null_mut(),
                WM_TEST_CUSTOM,
                WM_TEST_CUSTOM,
                PM_REMOVE
            ),
            0
        );
        assert_eq!(tmsg.wParam, 42);
        let mut tmsg2: MSG = std::mem::zeroed();
        PeekMessageW(
            &mut tmsg2,
            ptr::null_mut(),
            WM_TEST_CUSTOM,
            WM_TEST_CUSTOM,
            PM_REMOVE,
        );
        assert_eq!(tmsg2.wParam, 43);

        // registered window messages
        let reg_name = wide_string("kikizake-registered-message");
        let reg_id = RegisterWindowMessageW(reg_name.as_ptr());
        assert!(reg_id >= 0xC000, "registered id in range ({reg_id:#x})");
        let reg_name_a: Vec<u8> = b"kikizake-registered-ansi\0".to_vec();
        let reg_id_a = RegisterWindowMessageA(reg_name_a.as_ptr());
        assert!(reg_id_a >= 0xC000);
        eprintln!("registered ids {reg_id:#x} {reg_id_a:#x}");

        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]
fn send_notify_timeout_and_callback_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        // synchronous send to our own window - processed through the wndproc
        let r1 = SendMessageW(hwnd, WM_TEST_CUSTOM, 10, 20);
        eprintln!("SendMessageW result {r1}");
        let r2 = SendMessageA(hwnd, WM_TEST_CUSTOM, 10, 20);
        eprintln!("SendMessageA result {r2}");
        eprintln!("InSendMessage outside handler {}", InSendMessage());
        eprintln!("InSendMessageEx {:#x}", InSendMessageEx(ptr::null()));

        let sn1 = SendNotifyMessageW(hwnd, WM_TEST_CUSTOM, 0, 0);
        eprintln!("SendNotifyMessageW result {sn1}");
        let sn2 = SendNotifyMessageA(hwnd, WM_TEST_CUSTOM, 0, 0);
        eprintln!("SendNotifyMessageA result {sn2}");
        // drain anything the notify left in the queue
        let mut drain: MSG = std::mem::zeroed();
        while PeekMessageW(&mut drain, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&drain);
        }

        let mut result = 0usize;
        let to1 = SendMessageTimeoutW(hwnd, WM_TEST_CUSTOM, 0, 0, SMTO_NORMAL, 1000, &mut result);
        eprintln!("SendMessageTimeoutW result {to1}");
        let to2 = SendMessageTimeoutA(hwnd, WM_TEST_CUSTOM, 0, 0, SMTO_NORMAL, 1000, &mut result);
        eprintln!("SendMessageTimeoutA result {to2}");

        static CALLBACK_HIT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        unsafe extern "system" fn send_cb(
            _hwnd: windows_sys::Win32::Foundation::HWND,
            _msg: u32,
            _data: usize,
            _result: isize,
        ) {
            CALLBACK_HIT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        CALLBACK_HIT.store(0, std::sync::atomic::Ordering::SeqCst);
        let cb1 = SendMessageCallbackW(hwnd, WM_TEST_CUSTOM, 0, 0, Some(send_cb), 0);
        eprintln!("SendMessageCallbackW result {cb1}");
        let cb2 = SendMessageCallbackA(hwnd, WM_TEST_CUSTOM, 0, 0, Some(send_cb), 0);
        eprintln!("SendMessageCallbackA result {cb2}");
        // callbacks fire when the thread processes messages
        let mut cmsg: MSG = std::mem::zeroed();
        for _ in 0..50 {
            if PeekMessageW(&mut cmsg, ptr::null_mut(), 0, 0, PM_REMOVE) == 0 {
                std::thread::sleep(std::time::Duration::from_millis(2));
                continue;
            }
            DispatchMessageW(&cmsg);
        }
        let hits = CALLBACK_HIT.load(std::sync::atomic::Ordering::SeqCst);
        eprintln!("send callbacks fired {hits}");
        assert!(hits >= 1, "at least one callback fired");

        // dlgitem variants on the window itself
        let sd1 = SendDlgItemMessageW(hwnd, 0, WM_TEST_CUSTOM, 0, 0);
        eprintln!("SendDlgItemMessageW result {sd1}");
        let sd2 = SendDlgItemMessageA(hwnd, 0, WM_TEST_CUSTOM, 0, 0);
        eprintln!("SendDlgItemMessageA result {sd2}");

        // reply outside a send context fails genuinely
        eprintln!("ReplyMessage outside-send result {}", ReplyMessage(0));

        // wait functions with zero timeout - return immediately either way
        let mw = MsgWaitForMultipleObjects(0, ptr::null(), 0, 0, QS_ALLEVENTS);
        eprintln!("MsgWaitForMultipleObjects {mw:#x}");
        let mwx = MsgWaitForMultipleObjectsEx(0, ptr::null(), 0, QS_ALLEVENTS, 0);
        eprintln!("MsgWaitForMultipleObjectsEx {mwx:#x}");

        // dialog message processing on a non-dialog window - false
        let mut dmsg: MSG = std::mem::zeroed();
        dmsg.hwnd = hwnd;
        dmsg.message = WM_KEYDOWN;
        dmsg.wParam = VK_TAB as usize;
        eprintln!("IsDialogMessageW {}", IsDialogMessageW(hwnd, &dmsg));
        eprintln!("IsDialogMessageA {}", IsDialogMessageA(hwnd, &dmsg));

        eprintln!("IsWow64Message {}", IsWow64Message());

        // accelerator translation without a table - failure paths are genuine
        let acc_ok = TranslateAcceleratorW(hwnd, ptr::null_mut(), &dmsg);
        eprintln!("TranslateAcceleratorW null-table result {acc_ok}");
        let acc_a = TranslateAcceleratorA(hwnd, ptr::null_mut(), &dmsg);
        eprintln!("TranslateAcceleratorA result {acc_a}");
        let mdi = TranslateMDISysAccel(hwnd, &dmsg);
        eprintln!("TranslateMDISysAccel non-mdi result {mdi}");

        // message filter management - query shape is genuine execution
        let cfm = ChangeWindowMessageFilter(WM_TEST_CUSTOM, MSGFLT_ADD);
        eprintln!("ChangeWindowMessageFilter result {cfm}");
        let mut stat: CHANGEFILTERSTRUCT = std::mem::zeroed();
        stat.cbSize = std::mem::size_of::<CHANGEFILTERSTRUCT>() as u32;
        let cfmx = ChangeWindowMessageFilterEx(hwnd, WM_TEST_CUSTOM, MSGFLT_ALLOW, &mut stat);
        eprintln!("ChangeWindowMessageFilterEx result {cfmx}");

        // message queue size hint - can only shrink to minimum or grow
        eprintln!("SetMessageQueue result {}", SetMessageQueue(64));

        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]
fn messagebox_validation_failure_paths_execute() {
    unsafe {
        // the box never appears: an invalid owner window fails validation inside
        // user32 before any UI is created - genuine execution, zero interaction.
        let caption: Vec<u8> = b"kikizake\0".to_vec();
        let text: Vec<u8> = b"body\0".to_vec();
        let invalid = 1isize as windows_sys::Win32::Foundation::HWND;
        let mb = MessageBoxA(invalid, text.as_ptr(), caption.as_ptr(), MB_OK);
        eprintln!(
            "MessageBoxA invalid-owner result {mb} err {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let capw = wide_string("kikizake");
        let textw = wide_string("body");
        let mbw = MessageBoxW(invalid, textw.as_ptr(), capw.as_ptr(), MB_OK);
        eprintln!("MessageBoxW invalid-owner result {mbw}");
        let mbx = MessageBoxExA(invalid, text.as_ptr(), caption.as_ptr(), MB_OK, 0);
        eprintln!("MessageBoxExA result {mbx}");
        let mbxw = MessageBoxExW(invalid, textw.as_ptr(), capw.as_ptr(), MB_OK, 0);
        eprintln!("MessageBoxExW result {mbxw}");

        let mut mbp: MSGBOXPARAMSW = std::mem::zeroed();
        mbp.cbSize = std::mem::size_of::<MSGBOXPARAMSW>() as u32;
        mbp.hwndOwner = invalid;
        mbp.lpszText = textw.as_ptr();
        mbp.lpszCaption = capw.as_ptr();
        mbp.dwStyle = MB_OK;
        let mbi = MessageBoxIndirectW(&mbp);
        eprintln!("MessageBoxIndirectW result {mbi}");
        let mut mbpa: MSGBOXPARAMSA = std::mem::zeroed();
        mbpa.cbSize = std::mem::size_of::<MSGBOXPARAMSA>() as u32;
        mbpa.hwndOwner = invalid;
        mbpa.lpszText = text.as_ptr();
        mbpa.lpszCaption = caption.as_ptr();
        mbpa.dwStyle = MB_OK;
        let mbia = MessageBoxIndirectA(&mbpa);
        eprintln!("MessageBoxIndirectA result {mbia}");
    }
}
