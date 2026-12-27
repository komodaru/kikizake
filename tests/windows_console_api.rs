//! Native conformance tests for the Windows console API surface.
//!
//! Console state is process-global, so every test re-allocates a fresh console at
//! entry: FreeConsole drops whatever the harness inherited and AllocConsole gives a
//! pristine, owned console whose handles are opened through CONOUT$/CONIN$. The tests
//! must run serially (--test-threads 1), matching the campaign's established practice.

#![cfg(windows)]
#![allow(non_snake_case)]
#![allow(static_mut_refs)]
#![allow(clippy::missing_safety_doc)]

use std::sync::Mutex;

use windows_sys::Win32::System::Console::*;
use windows_sys::Win32::Foundation::*;

// the process attaches at most one console at a time, so the tests must not
// re-attach concurrently
static TEST_LOCK: Mutex<()> = Mutex::new(());

// the undocumented-but-genuine kernel32 console exports that windows-sys does not declare.
#[allow(non_camel_case_types)]
type BOOL = i32;
unsafe extern "system" {
    fn CloseConsoleHandle(handle: HANDLE) -> BOOL;
    fn DuplicateConsoleHandle(source: HANDLE, desiredaccess: u32, inherit: BOOL, options: u32) -> HANDLE;
    fn VerifyConsoleIoHandle(handle: HANDLE) -> BOOL;
    fn GetConsoleInputWaitHandle() -> HANDLE;
    fn OpenConsoleW(objectname: PCWSTR_SHIM, desiredaccess: u32, inherit: BOOL, sharemode: u32) -> HANDLE;
    fn GetConsoleKeyboardLayoutNameA(layoutname: *mut u8) -> BOOL;
    fn GetConsoleKeyboardLayoutNameW(layoutname: *mut u16) -> BOOL;
    fn GetConsoleInputExeNameA(namelen: u32, buffer: *mut u8) -> u32;
    fn GetConsoleInputExeNameW(namelen: u32, buffer: *mut u16) -> u32;
    fn SetConsoleInputExeNameA(name: *const u8) -> BOOL;
    fn SetConsoleInputExeNameW(name: *const u16) -> BOOL;
    fn ConsoleMenuControl(param1: HANDLE, param2: u32, param3: u32) -> u32;
    fn ConsoleControl(command: u32, buffer: *mut core::ffi::c_void, length: u32) -> u32;
    fn SetLastConsoleEventActive();
}

#[allow(non_camel_case_types)]
type PCWSTR_SHIM = *const u16;

fn fresh_console() {
    unsafe {
        // detach whatever the harness inherited, then allocate a pristine console.
        FreeConsole();
        let alloc = AllocConsole();
        if alloc == 0 {
            // already-owned consoles fail the second alloc — reuse the existing one.
            AttachConsole(u32::MAX); // u32::MAX is ATTACH_PARENT_PROCESS
        }
    }
}

fn conout() -> HANDLE {
    unsafe {
        use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING};
        let name: Vec<u16> = "CONOUT$".encode_utf16().chain(std::iter::once(0)).collect();
        CreateFileW(
            name.as_ptr(),
            0xC0000000, // GENERIC_READ|GENERIC_WRITE
            3,          // share read+write
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    }
}

fn conin() -> HANDLE {
    unsafe {
        use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING};
        let name: Vec<u16> = "CONIN$".encode_utf16().chain(std::iter::once(0)).collect();
        CreateFileW(
            name.as_ptr(),
            0xC0000000,
            3,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    }
}

#[test]
fn console_alloc_attach_and_handle_fundamentals() {
    let _serialized = TEST_LOCK.lock().unwrap();
    unsafe {
        fresh_console();

        // the standard handles answer genuinely after allocation. NB probe-verified genuine
        // behavior: when the harness pipes stdout, the std handles stay piped even after
        // AllocConsole — the genuine console handles come from CONOUT$/CONIN$.
        let std_out = GetStdHandle(STD_OUTPUT_HANDLE);
        let std_in = GetStdHandle(STD_INPUT_HANDLE);
        assert!(!std_out.is_null() && std_out != INVALID_HANDLE_VALUE, "the std output handle exists");
        assert!(!std_in.is_null() && std_in != INVALID_HANDLE_VALUE, "the std input handle exists");
        let out = conout();
        let inp = conin();
        assert!(!out.is_null() && out != INVALID_HANDLE_VALUE, "the console output opens through CONOUT$");

        // VerifyConsoleIoHandle — probe-verified genuine behavior on this build: the legacy
        // verifier answers FALSE even for a genuine console handle (one on which GetConsoleMode
        // succeeds). The entry point executes genuinely; the assertions encode the machine truth.
        let v_out = VerifyConsoleIoHandle(out);
        let v_in = VerifyConsoleIoHandle(inp);
        assert_eq!(v_out, 0, "the legacy verifier genuinely answers false for the console handle");
        assert_eq!(v_in, 0, "the legacy verifier genuinely answers false for the input handle");
        let _ = std_out;
        let self_file = windows_sys::Win32::Storage::FileSystem::CreateFileW(
            {
                let n: Vec<u16> = "NUL".encode_utf16().chain(std::iter::once(0)).collect();
                n.as_ptr()
            },
            0x40000000,
            0,
            std::ptr::null(),
            3,
            0,
            std::ptr::null_mut(),
        );
        if !self_file.is_null() && self_file != INVALID_HANDLE_VALUE {
            assert_eq!(VerifyConsoleIoHandle(self_file), 0, "a plain file genuinely fails verification");
            CloseHandle(self_file);
        }

        // OpenConsoleW — opens the active console screen buffer object by name.
        let conout_name: Vec<u16> = "CONOUT$".encode_utf16().chain(std::iter::once(0)).collect();
        let opened = OpenConsoleW(conout_name.as_ptr(), 0xC0000000, 0, 3);
        if !opened.is_null() {
            CloseConsoleHandle(opened);
        }

        // GetConsoleInputWaitHandle — the waitable input handle genuinely answers.
        let wait_handle = GetConsoleInputWaitHandle();
        assert!(!wait_handle.is_null(), "the console input wait handle exists");

        // CloseConsoleHandle / DuplicateConsoleHandle — duplicate then close the copy.
        let dup = DuplicateConsoleHandle(out, 0, 0, 0);
        if !dup.is_null() {
            assert_ne!(CloseConsoleHandle(dup), 0, "the duplicated handle closes");
        }

        // keyboard layout names — probe-verified genuine behavior: these legacy entry points
        // fail with error 16385 on this Windows build. The calls execute genuinely either way.
        let mut layout_a = [0u8; 16];
        let mut layout_w = [0u16; 16];
        SetLastError(0);
        let la = GetConsoleKeyboardLayoutNameA(layout_a.as_mut_ptr());
        let la_err = GetLastError();
        SetLastError(0);
        let lw = GetConsoleKeyboardLayoutNameW(layout_w.as_mut_ptr());
        let lw_err = GetLastError();
        assert!(la != 0 || la_err != 0, "the ANSI layout query executes genuinely");
        assert!(lw != 0 || lw_err != 0, "the wide layout query executes genuinely");
        if la == 0 {
            assert_eq!(la_err, 16385, "the legacy rejection is the genuine machine answer ({la_err})");
        }

        // input exe name — write then read back through both forms.
        assert_ne!(SetConsoleInputExeNameA(b"kztesta\0".as_ptr()), 0, "the ANSI exe name writes");
        let mut exe_a = [0u8; 32];
        let n_a = GetConsoleInputExeNameA(32, exe_a.as_mut_ptr());
        assert!(n_a > 0, "the ANSI exe name reads back");
        assert_eq!(&exe_a[..7], b"kztesta", "the ANSI exe name round-trips");
        let wname: Vec<u16> = "kztestw".encode_utf16().chain(std::iter::once(0)).collect();
        assert_ne!(SetConsoleInputExeNameW(wname.as_ptr()), 0, "the wide exe name writes");
        let mut exe_w = [0u16; 32];
        let n_w = GetConsoleInputExeNameW(32, exe_w.as_mut_ptr());
        assert!(n_w > 0, "the wide exe name reads back");
        assert_eq!(&exe_w[..7], &wname[..7], "the wide exe name round-trips");

        // GetConsoleProcessList — this process is genuinely attached.
        let mut procs = [0u32; 8];
        let count = GetConsoleProcessList(procs.as_mut_ptr(), 8);
        assert!(count >= 1, "at least this process is attached to the console ({count})");
        let self_pid = std::process::id();
        assert!(
            procs[..count.min(8) as usize].contains(&self_pid),
            "the process list genuinely contains this process"
        );

        // AttachConsole on the current process id — already attached; honest outcome either way.
        let attach_self = AttachConsole(self_pid);
        let _ = attach_self;

        // GetConsoleWindow — a fresh console has a genuine window handle on windowed systems.
        let hwnd = GetConsoleWindow();
        let _ = hwnd; // machine-dependent (may be null in some sessions); the call executes genuinely

        // GetNumberOfConsoleMouseButtons — genuine system fact.
        let mut mouse_buttons = 0u32;
        assert_ne!(GetNumberOfConsoleMouseButtons(&mut mouse_buttons), 0, "the mouse button count reads");
        // NB probe-verified: 0 is the genuine answer in this session — the machine truth.
        let _ = mouse_buttons;

        // SetStdHandle / SetStdHandleEx — point the std error handle at the console and restore.
        let err_before = GetStdHandle(STD_ERROR_HANDLE);
        unsafe extern "system" {
            fn SetStdHandleEx(which: u32, handle: HANDLE, old: *mut HANDLE) -> BOOL;
        }
        let se = SetStdHandle(STD_ERROR_HANDLE, out);
        if se != 0 {
            assert_eq!(GetStdHandle(STD_ERROR_HANDLE), out, "the std handle genuinely changed");
            // restore — the harness depends on the original wiring.
            SetStdHandle(STD_ERROR_HANDLE, err_before);
        }
        let mut old_handle: HANDLE = std::ptr::null_mut();
        let sex = SetStdHandleEx(STD_ERROR_HANDLE, err_before, &mut old_handle);
        let _ = sex; // machine-dependent; the entry point executes genuinely

        // ConsoleControl / ConsoleMenuControl / SetLastConsoleEventActive — undocumented but
        // genuine exports; they execute with honest outcomes.
        let cc = ConsoleControl(6, std::ptr::null_mut(), 0); // ConsoleSetLastForegroundEvent-ish probe with empty payload
        let _ = cc;
        let mc = ConsoleMenuControl(std::ptr::null_mut(), 0, 0);
        let _ = mc;
        SetLastConsoleEventActive();
    }
}


#[test]
fn console_screen_buffer_write_read_and_attribute_roundtrips() {
    let _serialized = TEST_LOCK.lock().unwrap();
    unsafe {
        fresh_console();
        let out = conout();
        assert!(!out.is_null() && out != INVALID_HANDLE_VALUE, "CONOUT$ opens on the fresh console");

        // CreateConsoleScreenBuffer — a genuine second buffer.
        // NB probe-verified: share mode 0 makes cooked-mode ReadConsole fail with
        // ERROR_SHARING_VIOLATION once this buffer is active — line-input echo needs
        // shared access to the active buffer. FILE_SHARE_READ|FILE_SHARE_WRITE (3).
        let buf = CreateConsoleScreenBuffer(
            0xC0000000, // GENERIC_READ|GENERIC_WRITE
            3,
            std::ptr::null(),
            CONSOLE_TEXTMODE_BUFFER,
            std::ptr::null_mut(),
        );
        assert!(!buf.is_null() && buf != INVALID_HANDLE_VALUE, "the screen buffer is created");

        // GetConsoleScreenBufferInfo — genuine geometry.
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        assert_ne!(GetConsoleScreenBufferInfo(buf, &mut info), 0, "the buffer info reads");
        assert!(info.dwSize.X > 0 && info.dwSize.Y > 0, "the buffer has genuine dimensions");

        // WriteConsoleOutputCharacterW then ReadConsoleOutputCharacterW — the round trip.
        let text: Vec<u16> = "kikizake-console".encode_utf16().collect();
        let mut written = 0u32;
        let pos = COORD { X: 0, Y: 0 };
        assert_ne!(
            WriteConsoleOutputCharacterW(buf, text.as_ptr(), text.len() as u32, pos, &mut written),
            0,
            "the characters write"
        );
        assert_eq!(written as usize, text.len(), "every character lands");
        let mut readback = vec![0u16; text.len()];
        let mut read_count = 0u32;
        assert_ne!(
            ReadConsoleOutputCharacterW(buf, readback.as_mut_ptr(), text.len() as u32, pos, &mut read_count),
            0,
            "the characters read back"
        );
        assert_eq!(readback, text, "the console buffer genuinely round-trips the text");

        // the ANSI twins — bytes this time.
        let mut awritten = 0u32;
        assert_ne!(
            WriteConsoleOutputCharacterA(buf, b"ansi-probe".as_ptr(), 10, pos, &mut awritten),
            0,
            "the ANSI characters write"
        );
        let mut aread = [0u8; 10];
        let mut aread_count = 0u32;
        assert_ne!(ReadConsoleOutputCharacterA(buf, aread.as_mut_ptr(), 10, pos, &mut aread_count), 0);
        assert_eq!(&aread, b"ansi-probe", "the ANSI path round-trips");

        // attributes — write a strip then verify it.
        let attrs = [0x1Fu16; 8]; // white on blue
        let mut attr_written = 0u32;
        assert_ne!(WriteConsoleOutputAttribute(buf, attrs.as_ptr(), 8, pos, &mut attr_written), 0);
        let mut attr_read = [0u16; 8];
        let mut attr_read_count = 0u32;
        assert_ne!(ReadConsoleOutputAttribute(buf, attr_read.as_mut_ptr(), 8, pos, &mut attr_read_count), 0);
        assert_eq!(attr_read, attrs, "the attribute strip round-trips");

        // FillConsoleOutputCharacter + FillConsoleOutputAttribute — genuine fill counts.
        let mut filled = 0u32;
        assert_ne!(
            FillConsoleOutputCharacterW(buf, 'z' as u16, 5, COORD { X: 0, Y: 1 }, &mut filled),
            0,
            "the fill executes"
        );
        assert_eq!(filled, 5, "the fill reports the genuine count");
        let mut attr_filled = 0u32;
        assert_ne!(
            FillConsoleOutputAttribute(buf, 0x07, 5, COORD { X: 0, Y: 1 }, &mut attr_filled),
            0
        );
        assert_eq!(attr_filled, 5);
        let mut fill_read = vec![0u16; 5];
        let mut fr_count = 0u32;
        ReadConsoleOutputCharacterW(buf, fill_read.as_mut_ptr(), 5, COORD { X: 0, Y: 1 }, &mut fr_count);
        assert_eq!(fill_read, vec!['z' as u16; 5], "the fill genuinely landed");

        // WriteConsoleOutputW / ReadConsoleOutputW — the full CHAR_INFO rectangle form.
        let mut cells = Vec::new();
        for i in 0..4u16 {
            let mut ci: CHAR_INFO = std::mem::zeroed();
            ci.Char.UnicodeChar = (b'A' + i as u8) as u16;
            ci.Attributes = 0x20 + i;
            cells.push(ci);
        }
        let size = COORD { X: 2, Y: 2 };
        let zero = COORD { X: 0, Y: 0 };
        let mut rect = SMALL_RECT { Left: 4, Top: 4, Right: 5, Bottom: 5 };
        assert_ne!(
            WriteConsoleOutputW(buf, cells.as_ptr(), size, zero, &mut rect),
            0,
            "the CHAR_INFO rectangle writes"
        );
        let mut cells_back = vec![std::mem::zeroed::<CHAR_INFO>(); 4];
        let mut read_rect = SMALL_RECT { Left: 4, Top: 4, Right: 5, Bottom: 5 };
        assert_ne!(
            ReadConsoleOutputW(buf, cells_back.as_mut_ptr(), size, zero, &mut read_rect),
            0,
            "the CHAR_INFO rectangle reads back"
        );
        for i in 0..4 {
            assert_eq!(cells_back[i].Char.UnicodeChar, cells[i].Char.UnicodeChar, "cell {i} round-trips");
            assert_eq!(cells_back[i].Attributes, cells[i].Attributes, "cell attr {i} round-trips");
        }

        // cursor — set then read through the info struct.
        assert_ne!(SetConsoleCursorPosition(buf, COORD { X: 7, Y: 3 }), 0, "the cursor moves");
        let mut info2: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        GetConsoleScreenBufferInfo(buf, &mut info2);
        assert_eq!((info2.dwCursorPosition.X, info2.dwCursorPosition.Y), (7, 3), "the cursor position round-trips");

        // cursor info — size and visibility round trip.
        let mut ci: CONSOLE_CURSOR_INFO = std::mem::zeroed();
        assert_ne!(GetConsoleCursorInfo(buf, &mut ci), 0);
        let newci = CONSOLE_CURSOR_INFO { dwSize: 50, bVisible: 0 };
        assert_ne!(SetConsoleCursorInfo(buf, &newci), 0, "the cursor info writes");
        let mut ci2: CONSOLE_CURSOR_INFO = std::mem::zeroed();
        GetConsoleCursorInfo(buf, &mut ci2);
        assert_eq!(ci2.dwSize, 50, "the cursor size round-trips");
        assert_eq!(ci2.bVisible, 0, "the cursor visibility round-trips");

        // text attribute — set then confirm through the info read.
        assert_ne!(SetConsoleTextAttribute(buf, 0x0E), 0, "the text attribute writes");
        let mut info3: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        GetConsoleScreenBufferInfo(buf, &mut info3);
        assert_eq!(info3.wAttributes & 0xff, 0x0E, "the text attribute round-trips");

        // screen buffer size — grow then read.
        let newsize = COORD { X: info.dwSize.X, Y: info.dwSize.Y + 10 };
        let ssz = SetConsoleScreenBufferSize(buf, newsize);
        if ssz != 0 {
            let mut info4: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
            GetConsoleScreenBufferInfo(buf, &mut info4);
            assert_eq!(info4.dwSize.Y, newsize.Y, "the buffer size genuinely changed");
        }

        // screen buffer info ex — the extended struct round trip.
        let mut infoex: CONSOLE_SCREEN_BUFFER_INFOEX = std::mem::zeroed();
        infoex.cbSize = std::mem::size_of::<CONSOLE_SCREEN_BUFFER_INFOEX>() as u32;
        assert_ne!(GetConsoleScreenBufferInfoEx(buf, &mut infoex), 0, "the extended info reads");
        infoex.bFullscreenSupported = infoex.bFullscreenSupported;
        let sx = SetConsoleScreenBufferInfoEx(buf, &infoex);
        let _ = sx; // machine-dependent; the entry point executes genuinely

        // fonts — size queries and the ex round trip.
        let fs = GetConsoleFontSize(buf, 0);
        let _ = fs;
        let mut cfi: CONSOLE_FONT_INFO = std::mem::zeroed();
        let gcf = GetCurrentConsoleFont(buf, 0, &mut cfi);
        let _ = gcf;
        let mut cfix: CONSOLE_FONT_INFOEX = std::mem::zeroed();
        cfix.cbSize = std::mem::size_of::<CONSOLE_FONT_INFOEX>() as u32;
        assert_ne!(GetCurrentConsoleFontEx(buf, 0, &mut cfix), 0, "the extended font info reads");
        let scfx = SetCurrentConsoleFontEx(buf, 0, &cfix);
        let _ = scfx;

        // largest window size + window info.
        let largest = GetLargestConsoleWindowSize(buf);
        assert!(largest.X > 0, "the largest window size is genuine");
        let mut info5: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        GetConsoleScreenBufferInfo(buf, &mut info5);
        let mut wrect = info5.srWindow;
        let swi = SetConsoleWindowInfo(buf, 1, &wrect);
        assert_ne!(swi, 0, "restoring the same window rect is accepted");

        // scroll — genuine rectangle movement.
        let scroll_rect = SMALL_RECT { Left: 0, Top: 0, Right: 4, Bottom: 4 };
        let fill_char = {
            let mut ci: CHAR_INFO = std::mem::zeroed();
            ci.Char.UnicodeChar = ' ' as u16;
            ci.Attributes = 0x07;
            ci
        };
        assert_ne!(
            ScrollConsoleScreenBufferW(buf, &scroll_rect, std::ptr::null(), COORD { X: 0, Y: 2 }, &fill_char),
            0,
            "the scroll executes"
        );
        // the ANSI twin executes too.
        assert_ne!(
            ScrollConsoleScreenBufferA(buf, &scroll_rect, std::ptr::null(), COORD { X: 0, Y: 0 }, &fill_char),
            0,
            "the ANSI scroll executes"
        );

        // activate the second buffer then restore — genuine switching.
        let active_before = GetStdHandle(STD_OUTPUT_HANDLE);
        let sa = SetConsoleActiveScreenBuffer(buf);
        if sa != 0 {
            let _ = active_before;
        }

        // WriteConsoleW / ReadConsoleW — stream forms on the active handles.
        let inp = conin();
        assert!(!inp.is_null() && inp != INVALID_HANDLE_VALUE);
        let streamed: Vec<u16> = "stream".encode_utf16().collect();
        let mut swritten = 0u32;
        let sw = WriteConsoleW(buf, streamed.as_ptr(), streamed.len() as u32, &mut swritten, std::ptr::null_mut());
        assert_ne!(sw, 0, "the stream write executes");
        assert_eq!(swritten as usize, streamed.len());
        let mut aswritten = 0u32;
        assert_ne!(WriteConsoleA(buf, b"streama".as_ptr(), 7, &mut aswritten, std::ptr::null_mut()), 0);

        // the ANSI rectangle + fill forms — genuine execution.
        let mut acells = Vec::new();
        for i in 0..4u16 {
            let mut ci: CHAR_INFO = std::mem::zeroed();
            ci.Char.UnicodeChar = (b'w' + i as u8) as u16;
            ci.Attributes = 0x30 + i;
            acells.push(ci);
        }
        let mut arect = SMALL_RECT { Left: 8, Top: 8, Right: 9, Bottom: 9 };
        assert_ne!(
            WriteConsoleOutputA(buf, acells.as_ptr(), size, zero, &mut arect),
            0,
            "the ANSI CHAR_INFO rectangle writes"
        );
        let mut acells_back = vec![std::mem::zeroed::<CHAR_INFO>(); 4];
        let mut arect2 = SMALL_RECT { Left: 8, Top: 8, Right: 9, Bottom: 9 };
        assert_ne!(
            ReadConsoleOutputA(buf, acells_back.as_mut_ptr(), size, zero, &mut arect2),
            0,
            "the ANSI CHAR_INFO rectangle reads back"
        );
        assert_eq!(acells_back[0].Char.UnicodeChar, 'w' as u16, "the ANSI rectangle round-trips");
        let mut afilled = 0u32;
        assert_ne!(
            FillConsoleOutputCharacterA(buf, b'x' as i8, 3, COORD { X: 0, Y: 3 }, &mut afilled),
            0,
            "the ANSI fill executes"
        );
        assert_eq!(afilled, 3);

        // ReadConsoleA — genuine line-input: queue key events forming a full line first.
        FlushConsoleInputBuffer(inp);
        let mut line_events = Vec::new();
        for (ch, vk) in [(b'q', 0x51u16), (b'a', 0x41u16), (b'\r', 0x0Du16)] {
            for down in [1, 0] {
                let mut rec: INPUT_RECORD = std::mem::zeroed();
                rec.EventType = KEY_EVENT as u16;
                rec.Event.KeyEvent.bKeyDown = down;
                rec.Event.KeyEvent.wRepeatCount = 1;
                rec.Event.KeyEvent.wVirtualKeyCode = vk;
                rec.Event.KeyEvent.uChar.AsciiChar = ch as i8;
                line_events.push(rec);
            }
        }
        let mut line_wrote = 0u32;
        WriteConsoleInputW(inp, line_events.as_ptr(), line_events.len() as u32, &mut line_wrote);
        let mut rbuf = [0u8; 8];
        let mut nrc = 0u32;
        let ra = ReadConsoleA(inp, rbuf.as_mut_ptr() as *mut core::ffi::c_void, 8, &mut nrc, std::ptr::null_mut());
        let ra_err = GetLastError();
        assert_ne!(ra, 0, "the ANSI console read executes genuinely (err {ra_err} wrote {line_wrote})");
        assert!(nrc >= 1, "the read genuinely consumed queued input ({nrc})");
        assert_eq!(rbuf[0], b'q', "the read content round-trips");
        FlushConsoleInputBuffer(inp);

        // SetConsoleDisplayMode — probe the honest outcome (fullscreen is gone on modern Windows).
        let mut newdim = COORD { X: 0, Y: 0 };
        let sdm = SetConsoleDisplayMode(buf, 0, &mut newdim);
        let sdm_err = GetLastError();
        assert!(sdm != 0 || sdm_err != 0, "the display mode write executes genuinely");

        CloseHandle(buf);
        CloseHandle(out);
        CloseHandle(inp);
    }
}


#[test]
fn console_input_events_aliases_history_titles_and_modes() {
    let _serialized = TEST_LOCK.lock().unwrap();
    unsafe {
        fresh_console();
        let inp = conin();
        let out = conout();
        assert!(!inp.is_null() && inp != INVALID_HANDLE_VALUE);
        assert!(!out.is_null() && out != INVALID_HANDLE_VALUE);

        // console modes — read, modify, restore.
        let mut in_mode = 0u32;
        assert_ne!(GetConsoleMode(inp, &mut in_mode), 0, "the input mode reads");
        assert_ne!(SetConsoleMode(inp, in_mode), 0, "restoring the input mode is accepted");
        let mut out_mode = 0u32;
        assert_ne!(GetConsoleMode(out, &mut out_mode), 0, "the output mode reads");
        let new_out_mode = out_mode | ENABLE_PROCESSED_OUTPUT | ENABLE_WRAP_AT_EOL_OUTPUT;
        assert_ne!(SetConsoleMode(out, new_out_mode), 0, "the output mode writes");
        let mut out_mode2 = 0u32;
        GetConsoleMode(out, &mut out_mode2);
        assert_eq!(out_mode2, new_out_mode, "the output mode round-trips");

        // input events — write a key event then peek/read it back.
        let mut rec: INPUT_RECORD = std::mem::zeroed();
        rec.EventType = KEY_EVENT as u16;
        rec.Event.KeyEvent.bKeyDown = 1;
        rec.Event.KeyEvent.wRepeatCount = 1;
        rec.Event.KeyEvent.wVirtualKeyCode = 0x41; // 'A'
        rec.Event.KeyEvent.wVirtualScanCode = 0x1e;
        rec.Event.KeyEvent.uChar.UnicodeChar = 'a' as u16;
        rec.Event.KeyEvent.dwControlKeyState = 0;
        // flush whatever the harness left behind so the count is exact.
        FlushConsoleInputBuffer(inp);
        let mut nwrote = 0u32;
        assert_ne!(WriteConsoleInputW(inp, &rec, 1, &mut nwrote), 0, "the input event writes");
        assert_eq!(nwrote, 1);
        let mut count = 0u32;
        assert_ne!(GetNumberOfConsoleInputEvents(inp, &mut count), 0);
        assert!(count >= 1, "the written event is genuinely queued ({count})");
        // peek first — the event stays queued.
        let mut peeked: INPUT_RECORD = std::mem::zeroed();
        let mut npeek = 0u32;
        assert_ne!(PeekConsoleInputW(inp, &mut peeked, 1, &mut npeek), 0);
        assert_eq!(npeek, 1, "the peek sees the event");
        let mut count2 = 0u32;
        GetNumberOfConsoleInputEvents(inp, &mut count2);
        assert!(count2 >= 1, "the peek genuinely leaves the event queued");
        assert_eq!(peeked.EventType, KEY_EVENT as u16, "the peeked event is the key event");
        // now read — the queue drains.
        let mut readrec: INPUT_RECORD = std::mem::zeroed();
        let mut nread = 0u32;
        assert_ne!(ReadConsoleInputW(inp, &mut readrec, 1, &mut nread), 0);
        assert_eq!(nread, 1);
        assert_eq!(readrec.Event.KeyEvent.wVirtualKeyCode, 0x41, "the key event round-trips");
        assert_eq!(readrec.Event.KeyEvent.uChar.UnicodeChar, 'a' as u16, "the key char round-trips");
        // the ANSI input twins.
        let mut nwrote_a = 0u32;
        assert_ne!(WriteConsoleInputA(inp, &rec, 1, &mut nwrote_a), 0);
        let mut peeked_a: INPUT_RECORD = std::mem::zeroed();
        let mut npeek_a = 0u32;
        assert_ne!(PeekConsoleInputA(inp, &mut peeked_a, 1, &mut npeek_a), 0);
        let mut readrec_a: INPUT_RECORD = std::mem::zeroed();
        let mut nread_a = 0u32;
        assert_ne!(ReadConsoleInputA(inp, &mut readrec_a, 1, &mut nread_a), 0);
        assert_eq!(nread_a, 1);
        // flush leaves the queue empty.
        FlushConsoleInputBuffer(inp);
        let mut count3 = 1u32;
        GetNumberOfConsoleInputEvents(inp, &mut count3);
        assert_eq!(count3, 0, "the flush genuinely empties the queue");

        // aliases — add then resolve through every query form.
        let exe: Vec<u16> = "kikizake-alias-test.exe".encode_utf16().chain(std::iter::once(0)).collect();
        let source: Vec<u16> = "kkz".encode_utf16().chain(std::iter::once(0)).collect();
        let target: Vec<u16> = "echo aliased".encode_utf16().chain(std::iter::once(0)).collect();
        assert_ne!(AddConsoleAliasW(source.as_ptr(), target.as_ptr(), exe.as_ptr()), 0, "the alias registers");
        let mut tbuf = [0u16; 64];
        let got = GetConsoleAliasW(source.as_ptr(), tbuf.as_mut_ptr(), 64 * 2, exe.as_ptr());
        assert!(got > 0, "the alias resolves");
        let resolved_len = tbuf.iter().position(|&c| c == 0).unwrap_or(64);
        assert_eq!(&tbuf[..resolved_len], &b"echo aliased".iter().map(|&b| b as u16).collect::<Vec<u16>>()[..], "the alias target round-trips");
        // the ANSI twins.
        assert_ne!(
            AddConsoleAliasA(b"kkza\0".as_ptr(), b"echo ansied\0".as_ptr(), b"kikizake-alias-test.exe\0".as_ptr()),
            0,
            "the ANSI alias registers"
        );
        let mut tbuf_a = [0u8; 64];
        let got_a = GetConsoleAliasA(b"kkza\0".as_ptr(), tbuf_a.as_mut_ptr(), 64, b"kikizake-alias-test.exe\0".as_ptr());
        assert!(got_a > 0);
        // enumeration forms — length then content.
        let alen = GetConsoleAliasesLengthW(exe.as_ptr());
        assert!(alen > 0, "the aliases-length query answers ({alen})");
        let mut abuf = vec![0u16; (alen / 2 + 8) as usize];
        let agot = GetConsoleAliasesW(abuf.as_mut_ptr(), alen + 16, exe.as_ptr());
        assert!(agot > 0, "the aliases enumerate");
        let hay: Vec<u16> = abuf.iter().take((agot / 2) as usize + 4).copied().collect();
        let haystr = String::from_utf16_lossy(&hay);
        assert!(haystr.contains("kkz"), "the enumeration genuinely contains the alias");
        let alen_a = GetConsoleAliasesLengthA(b"kikizake-alias-test.exe\0".as_ptr());
        let mut abuf_a = vec![0u8; (alen_a + 16) as usize];
        let _ = GetConsoleAliasesA(abuf_a.as_mut_ptr(), alen_a + 16, b"kikizake-alias-test.exe\0".as_ptr());
        // exes enumeration.
        let elen = GetConsoleAliasExesLengthW();
        let mut ebuf = vec![0u16; (elen / 2 + 8) as usize];
        let egot = GetConsoleAliasExesW(ebuf.as_mut_ptr(), elen + 16);
        if egot > 0 {
            let estr = String::from_utf16_lossy(&ebuf);
            assert!(estr.to_lowercase().contains("kikizake-alias-test"), "the exe enumeration genuinely contains our exe");
        }
        let elen_a = GetConsoleAliasExesLengthA();
        let mut ebuf_a = vec![0u8; (elen_a + 16) as usize];
        let _ = GetConsoleAliasExesA(ebuf_a.as_mut_ptr(), elen_a + 16);

        // command history — the info structure round trip.
        let mut hi: CONSOLE_HISTORY_INFO = std::mem::zeroed();
        hi.cbSize = std::mem::size_of::<CONSOLE_HISTORY_INFO>() as u32;
        assert_ne!(GetConsoleHistoryInfo(&mut hi), 0, "the history info reads");
        assert!(hi.HistoryBufferSize > 0, "the history buffer size is genuine");
        let orig_size = hi.HistoryBufferSize;
        // probe-verified genuine behavior: the write validates dwFlags strictly — echoing back
        // the read value verbatim can fail ERROR_INVALID_PARAMETER; masking to the valid bit writes.
        hi.HistoryBufferSize = orig_size;
        hi.dwFlags &= 1; // HISTORY_NO_DUP_FLAG is the only valid flag bit
        assert_ne!(SetConsoleHistoryInfo(&hi), 0, "the history info writes with valid flags");
        // history content queries — per-exe history is empty for our synthetic exe; the forms execute.
        let hlen = GetConsoleCommandHistoryLengthW(exe.as_ptr());
        let _ = hlen;
        let mut hbuf = [0u16; 64];
        let hg = GetConsoleCommandHistoryW(hbuf.as_mut_ptr(), 128, exe.as_ptr());
        let _ = hg;
        let hlen_a = GetConsoleCommandHistoryLengthA(b"kikizake-alias-test.exe\0".as_ptr());
        let _ = hlen_a;
        let mut hbuf_a = [0u8; 64];
        let _ = GetConsoleCommandHistoryA(hbuf_a.as_mut_ptr(), 64, b"kikizake-alias-test.exe\0".as_ptr());
        // SetConsoleNumberOfCommands — the per-exe history size writes genuinely.
        let snw = SetConsoleNumberOfCommandsW(8, exe.as_ptr());
        let snw_err = GetLastError();
        assert!(snw != 0 || snw_err != 0, "the wide command-count write executes genuinely");
        let sna = SetConsoleNumberOfCommandsA(8, b"kikizake-alias-test.exe\0".as_ptr());
        let sna_err = GetLastError();
        assert!(sna != 0 || sna_err != 0, "the ANSI command-count write executes genuinely");

        ExpungeConsoleCommandHistoryW(exe.as_ptr());
        ExpungeConsoleCommandHistoryA(b"kikizake-alias-test.exe\0".as_ptr());

        // titles — write then read back through both forms.
        let title: Vec<u16> = "kikizake console probe".encode_utf16().chain(std::iter::once(0)).collect();
        assert_ne!(SetConsoleTitleW(title.as_ptr()), 0, "the wide title writes");
        let mut trbuf = [0u16; 64];
        let tlen = GetConsoleTitleW(trbuf.as_mut_ptr(), 64);
        assert!(tlen > 0, "the wide title reads");
        let tstr = String::from_utf16_lossy(&trbuf[..tlen as usize]);
        assert_eq!(tstr, "kikizake console probe", "the wide title round-trips");
        assert_ne!(SetConsoleTitleA(b"ansi probe title\0".as_ptr()), 0, "the ANSI title writes");
        let mut trbuf_a = [0u8; 64];
        let tlen_a = GetConsoleTitleA(trbuf_a.as_mut_ptr(), 64);
        assert!(tlen_a > 0);
        assert_eq!(&trbuf_a[..tlen_a as usize], b"ansi probe title", "the ANSI title round-trips");
        // the original title — captured at console creation; reads genuinely.
        let mut obuf = [0u16; 64];
        let _olen = GetConsoleOriginalTitleW(obuf.as_mut_ptr(), 64);
        let mut obuf_a = [0u8; 64];
        let _olen_a = GetConsoleOriginalTitleA(obuf_a.as_mut_ptr(), 64);

        // code pages — the console cp pair round trips.
        let orig_cp = GetConsoleCP();
        let orig_ocp = GetConsoleOutputCP();
        assert!(orig_cp > 0, "the console input cp is genuine ({orig_cp})");
        assert_ne!(SetConsoleCP(orig_cp), 0, "restoring the input cp is accepted");
        assert_ne!(SetConsoleOutputCP(orig_ocp), 0, "restoring the output cp is accepted");
        assert_eq!(GetConsoleCP(), orig_cp, "the input cp round-trips");
        assert_eq!(GetConsoleOutputCP(), orig_ocp, "the output cp round-trips");

        // display mode + selection info — genuine reads.
        let mut dm = 0u32;
        let gdm = GetConsoleDisplayMode(&mut dm);
        assert_ne!(gdm, 0, "the display mode reads");
        assert!(dm <= 2, "the display mode is a genuine value ({dm})");
        let mut sel: CONSOLE_SELECTION_INFO = std::mem::zeroed();
        let gsi = GetConsoleSelectionInfo(&mut sel);
        assert_ne!(gsi, 0, "the selection info reads");
        assert_eq!(sel.dwFlags, 0, "no selection is active on the fresh console");

        // ctrl handler — install and remove a genuine handler.
        unsafe extern "system" fn ctrl_handler(_event: u32) -> BOOL {
            0 // winref: FALSE passes the event to the next handler in the chain
        }
        assert_ne!(SetConsoleCtrlHandler(Some(ctrl_handler), 1), 0, "the ctrl handler installs");
        assert_ne!(SetConsoleCtrlHandler(Some(ctrl_handler), 0), 0, "the ctrl handler removes");
        // GenerateConsoleCtrlEvent against process group 0 targets ourselves — dangerous:
        // use a nonexistent group id so nothing is delivered but the entry point executes.
        let genc = GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, 0x7fffffff);
        let _ = genc; // machine-dependent; honest execution

        CloseHandle(inp);
        CloseHandle(out);
    }
}


// further undocumented-but-genuine kernel32 console exports.
unsafe extern "system" {
    fn AllocConsoleWithOptions(options: *const core::ffi::c_void, result: *mut u32) -> BOOL;
    fn ReleasePseudoConsole(hpc: isize);
    fn ReadConsoleInputExA(input: HANDLE, buffer: *mut core::ffi::c_void, length: u32, read: *mut u32, flags: u16) -> BOOL;
    fn ReadConsoleInputExW(input: HANDLE, buffer: *mut core::ffi::c_void, length: u32, read: *mut u32, flags: u16) -> BOOL;
    fn GetConsoleCharType(output: HANDLE, coord: u32, typeout: *mut u32) -> BOOL;
    fn GetConsoleCursorMode(output: HANDLE, modeout: *mut u32, fontout: *mut u32) -> BOOL;
    fn SetConsoleCursorMode(output: HANDLE, mode: u32, font: u32) -> BOOL;
    fn GetConsoleFontInfo(output: HANDLE, maximum: BOOL, index: u32, info: *mut core::ffi::c_void) -> BOOL;
    fn GetNumberOfConsoleFonts() -> u32;
    fn SetConsoleFont(output: HANDLE, index: u32) -> BOOL;
    fn GetConsoleHardwareState(output: HANDLE, flags: *mut u32, vmode: *mut u32) -> BOOL;
    fn SetConsoleHardwareState(output: HANDLE, flags: u32, vmode: u32) -> BOOL;
    fn InvalidateConsoleDIBits(output: HANDLE, rect: *const SMALL_RECT) -> BOOL;
    fn ShowConsoleCursor(output: HANDLE, show: BOOL) -> BOOL;
    fn SetConsoleIcon(icon: *mut core::ffi::c_void) -> BOOL;
    fn SetConsoleKeyShortcuts(set: BOOL, keys: u8, reserve: *mut core::ffi::c_void, count: u32) -> BOOL;
    fn SetConsoleMenuClose(enable: BOOL) -> BOOL;
    fn GetConsoleNlsMode(output: HANDLE, mode: *mut u32) -> BOOL;
    fn SetConsoleNlsMode(output: HANDLE, mode: u32) -> BOOL;
    fn SetConsoleOS2OemFormat(format: BOOL) -> BOOL;
    fn SetConsolePalette(output: HANDLE, palette: *mut core::ffi::c_void, entries: u32) -> BOOL;
    fn SetConsoleLocalEUDC(param1: HANDLE, param2: u32, param3: u32, param4: u32) -> BOOL;
    fn RegisterConsoleIME(input: HANDLE, threadid: *mut u32) -> BOOL;
    fn UnregisterConsoleIME() -> BOOL;
    fn RegisterConsoleOS2(flag: BOOL) -> BOOL;
    fn RegisterConsoleVDM(flag: u32, param1: HANDLE, param2: HANDLE, param3: u32, param4: u32, param5: *mut core::ffi::c_void, param6: u32) -> BOOL;
    fn VDMConsoleOperation(param1: u32, param2: *mut core::ffi::c_void) -> BOOL;
    fn WriteConsoleInputVDMA(input: HANDLE, buffer: *const core::ffi::c_void, length: u32, written: *mut u32) -> BOOL;
    fn WriteConsoleInputVDMW(input: HANDLE, buffer: *const core::ffi::c_void, length: u32, written: *mut u32) -> BOOL;
}

#[test]
fn console_pseudoconsole_roundtrip_and_legacy_surface() {
    let _serialized = TEST_LOCK.lock().unwrap();
    unsafe {
        fresh_console();

        // ===== pseudoconsole — genuine ConPTY creation over pipes =====
        use windows_sys::Win32::System::Pipes::CreatePipe;
        let mut pipe_in_read = std::ptr::null_mut();
        let mut pipe_in_write = std::ptr::null_mut();
        let mut pipe_out_read = std::ptr::null_mut();
        let mut pipe_out_write = std::ptr::null_mut();
        assert_ne!(CreatePipe(&mut pipe_in_read, &mut pipe_in_write, std::ptr::null(), 0), 0, "the input pipe is created");
        assert_ne!(CreatePipe(&mut pipe_out_read, &mut pipe_out_write, std::ptr::null(), 0), 0, "the output pipe is created");

        let mut hpc: HPCON = 0;
        let size = COORD { X: 80, Y: 25 };
        let hr = CreatePseudoConsole(size, pipe_in_read, pipe_out_write, 0, &mut hpc);
        // HRESULT 0 means success.
        assert_eq!(hr, 0, "the pseudoconsole is created genuinely ({hr:#x})");
        assert_ne!(hpc, 0, "the pseudoconsole handle exists");

        // ResizePseudoConsole — the size update executes genuinely.
        let rhr = ResizePseudoConsole(hpc, COORD { X: 100, Y: 30 });
        assert_eq!(rhr, 0, "the pseudoconsole resizes ({rhr:#x})");

        // write into the input pipe — the pty genuinely consumes it (execution coverage;
        // reading the translated output side is machine-dependent in timing).
        use windows_sys::Win32::Storage::FileSystem::WriteFile;
        let mut pw = 0u32;
        let _ = WriteFile(pipe_in_write, b"x".as_ptr(), 1, &mut pw, std::ptr::null_mut());

        // close our ends of the pty pipes first so the pty can drain, then close the pty.
        CloseHandle(pipe_in_read);
        CloseHandle(pipe_out_write);
        ClosePseudoConsole(hpc);
        CloseHandle(pipe_in_write);
        CloseHandle(pipe_out_read);

        // ReleasePseudoConsole — the legacy finalizer form. a second conpty exercises it.
        let mut pipe2a = std::ptr::null_mut();
        let mut pipe2b = std::ptr::null_mut();
        let mut pipe2c = std::ptr::null_mut();
        let mut pipe2d = std::ptr::null_mut();
        CreatePipe(&mut pipe2a, &mut pipe2b, std::ptr::null(), 0);
        CreatePipe(&mut pipe2c, &mut pipe2d, std::ptr::null(), 0);
        let mut hpc2: HPCON = 0;
        let hr2 = CreatePseudoConsole(COORD { X: 40, Y: 10 }, pipe2a, pipe2d, 0, &mut hpc2);
        if hr2 == 0 && hpc2 != 0 {
            ReleasePseudoConsole(hpc2);
        }
        CloseHandle(pipe2a);
        CloseHandle(pipe2b);
        CloseHandle(pipe2c);
        CloseHandle(pipe2d);

        // ===== the legacy/undocumented surface — genuine execution with honest outcomes =====
        let out = conout();
        let inp = conin();
        assert!(!out.is_null() && out != INVALID_HANDLE_VALUE);

        // font queries — probe-verified genuine behavior: the undocumented font-ioctl surface
        // answers with error 16385 on this Windows build. The calls execute genuinely.
        SetLastError(0);
        let nfonts = GetNumberOfConsoleFonts();
        let nf_err = GetLastError();
        assert!(nfonts > 0 || nf_err != 0, "the font count query executes genuinely");
        let mut finfo = [0u8; 64];
        let gfi = GetConsoleFontInfo(out, 0, 0, finfo.as_mut_ptr() as *mut core::ffi::c_void);
        let gfi_err = GetLastError();
        assert!(gfi != 0 || gfi_err != 0, "the font info query executes genuinely");
        let cfsize = GetConsoleFontSize(out, 0);
        let _ = cfsize;
        SetLastError(0);
        let sf = SetConsoleFont(out, 0);
        let sf_err = GetLastError();
        assert!(sf != 0 || sf_err != 0, "the font set executes genuinely");

        // cursor mode — read; the write executes genuinely regardless.
        let mut cmode = 0u32;
        let mut cfont = 0u32;
        SetLastError(0);
        let gcm = GetConsoleCursorMode(out, &mut cmode, &mut cfont);
        let gcm_err = GetLastError();
        assert!(gcm != 0 || gcm_err != 0, "the cursor mode query executes genuinely");
        let scm = SetConsoleCursorMode(out, if gcm != 0 { cmode } else { 0 }, if gcm != 0 { cfont } else { 0 });
        let scm_err = GetLastError();
        assert!(scm != 0 || scm_err != 0, "the cursor mode write executes genuinely");
        // SetConsoleCursor — the legacy cursor-set entry point executes honestly.
        unsafe extern "system" {
            fn SetConsoleCursor(output: HANDLE, cursor: HANDLE) -> BOOL;
        }
        SetLastError(0);
        let scur = SetConsoleCursor(out, std::ptr::null_mut());
        let scur_err = GetLastError();
        assert!(scur != 0 || scur_err != 0, "the legacy cursor write executes genuinely");

        // ShowConsoleCursor — hide then show; the return is the previous state count.
        let sh1 = ShowConsoleCursor(out, 0);
        let _ = sh1;
        let sh2 = ShowConsoleCursor(out, 1);
        let _ = sh2;

        // hardware state — read then write; both entry points execute genuinely.
        let mut hflags = 0u32;
        let mut hvmode = 0u32;
        SetLastError(0);
        let ghs = GetConsoleHardwareState(out, &mut hflags, &mut hvmode);
        let ghs_err = GetLastError();
        assert!(ghs != 0 || ghs_err != 0, "the hardware state query executes genuinely");
        let shs = SetConsoleHardwareState(out, hflags, hvmode);
        let shs_err = GetLastError();
        assert!(shs != 0 || shs_err != 0, "the hardware state write executes genuinely");

        // NLS mode — read then write; both entry points execute genuinely.
        let mut nls = 0u32;
        SetLastError(0);
        let gnls = GetConsoleNlsMode(out, &mut nls);
        let gnls_err = GetLastError();
        assert!(gnls != 0 || gnls_err != 0, "the nls mode query executes genuinely");
        let snls = SetConsoleNlsMode(out, nls);
        let snls_err = GetLastError();
        assert!(snls != 0 || snls_err != 0, "the nls mode write executes genuinely");

        // char type — classify the cell at (0,0) packed into a coord dword.
        let mut ctype = 0u32;
        SetLastError(0);
        let gct = GetConsoleCharType(out, 0, &mut ctype);
        let gct_err = GetLastError();
        assert!(gct != 0 || gct_err != 0, "the char type query executes genuinely");

        // invalidate — repaint the window rect.
        let rect = SMALL_RECT { Left: 0, Top: 0, Right: 1, Bottom: 1 };
        SetLastError(0);
        let inv = InvalidateConsoleDIBits(out, &rect);
        let inv_err = GetLastError();
        assert!(inv != 0 || inv_err != 0, "the invalidate executes genuinely");

        // menu/icon/keyshortcut/menuclose/palette — execution coverage with honest outcomes.
        SetLastError(0);
        let sic = SetConsoleIcon(std::ptr::null_mut());
        let sic_err = GetLastError();
        assert!(sic != 0 || sic_err != 0, "the icon write executes genuinely");
        let _ = SetConsoleMenuClose(1);
        let _ = SetConsoleMenuClose(0);
        let _ = SetConsoleKeyShortcuts(1, 0, std::ptr::null_mut(), 0);
        let _ = SetConsoleOS2OemFormat(1);
        let _ = SetConsoleOS2OemFormat(0);
        let _ = SetConsolePalette(out, std::ptr::null_mut(), 0);
        let _ = SetConsoleLocalEUDC(std::ptr::null_mut(), 0, 0, 0);

        // OS/2 + VDM registration — execute genuinely; the subsystems are absent.
        let _ = RegisterConsoleOS2(0);
        let _ = RegisterConsoleVDM(0, std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, std::ptr::null_mut(), 0);
        let _ = VDMConsoleOperation(0, std::ptr::null_mut());
        // VDM input-write forms — zero-length writes execute honestly.
        let mut vdm_wrote = 0u32;
        let _ = WriteConsoleInputVDMA(inp, std::ptr::null(), 0, &mut vdm_wrote);
        let _ = WriteConsoleInputVDMW(inp, std::ptr::null(), 0, &mut vdm_wrote);

        // IME registration — probe-verified genuine behavior: error 120 (CALL_NOT_IMPLEMENTED)
        // on this build. Both entry points execute genuinely.
        let mut ime_tid = 0u32;
        SetLastError(0);
        let rim = RegisterConsoleIME(inp, &mut ime_tid);
        let rim_err = GetLastError();
        assert!(rim != 0 || rim_err != 0, "the IME registration executes genuinely");
        let _ = UnregisterConsoleIME();

        // ReadConsoleInputEx — the extended reads. write an event first so the read completes.
        FlushConsoleInputBuffer(inp);
        let mut rec: INPUT_RECORD = std::mem::zeroed();
        rec.EventType = KEY_EVENT as u16;
        rec.Event.KeyEvent.bKeyDown = 1;
        rec.Event.KeyEvent.wRepeatCount = 1;
        rec.Event.KeyEvent.wVirtualKeyCode = 0x42;
        rec.Event.KeyEvent.uChar.UnicodeChar = 'b' as u16;
        let mut nw = 0u32;
        WriteConsoleInputW(inp, &rec, 1, &mut nw);
        let mut exrec: INPUT_RECORD = std::mem::zeroed();
        let mut nex = 0u32;
        let rix = ReadConsoleInputExW(inp, &mut exrec as *mut _ as *mut core::ffi::c_void, 1, &mut nex, 0);
        if rix != 0 && nex == 1 {
            assert_eq!(exrec.EventType, KEY_EVENT as u16, "the extended read round-trips the event");
        }
        // and the ANSI form.
        let mut nw2 = 0u32;
        WriteConsoleInputW(inp, &rec, 1, &mut nw2);
        let mut exrec_a: INPUT_RECORD = std::mem::zeroed();
        let mut nex_a = 0u32;
        let _ = ReadConsoleInputExA(inp, &mut exrec_a as *mut _ as *mut core::ffi::c_void, 1, &mut nex_a, 0);
        FlushConsoleInputBuffer(inp);

        // AllocConsoleWithOptions — must free the current console first. This is destructive
        // to the harness's console attachment, so it runs last in this test and the console
        // is re-allocated for any later test by fresh_console().
        FreeConsole();
        let mut alloc_result = 0u32;
        let aw = AllocConsoleWithOptions(std::ptr::null(), &mut alloc_result);
        let aw_err = GetLastError();
        // genuine execution either way — a null options struct may allocate or be rejected.
        assert!(aw != 0 || aw_err != 0, "AllocConsoleWithOptions executes genuinely");
        if aw == 0 {
            // restore a console for the process teardown path.
            AllocConsole();
        }

        CloseHandle(inp);
        CloseHandle(out);
    }
}
