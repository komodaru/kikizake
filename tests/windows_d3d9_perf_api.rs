//! Native smoke coverage for Direct3D 9's D3DPERF instrumentation exports.

#![cfg(windows)]

mod native {
    pub mod d3d9_fixture;
}

use native::d3d9_fixture::Runtime;

type BeginEvent = unsafe extern "system" fn(u32, *const u16) -> i32;
type EndEvent = unsafe extern "system" fn() -> i32;
type GetStatus = unsafe extern "system" fn() -> u32;
type QueryRepeatFrame = unsafe extern "system" fn() -> i32;
type VoidEvent = unsafe extern "system" fn(u32, *const u16);
type SetOptions = unsafe extern "system" fn(u32);

#[test]
fn d3d9_perf_events_and_status_exports_round_trip() {
    let Some(runtime) = Runtime::load() else {
        eprintln!("skipped: d3d9.dll is unavailable");
        return;
    };

    // SAFETY: runtime owns a live d3d9.dll while these exports are called.
    let (begin, end, status, repeat, marker, options, region) = unsafe {
        (
            runtime.export::<BeginEvent>(b"D3DPERF_BeginEvent\0"),
            runtime.export::<EndEvent>(b"D3DPERF_EndEvent\0"),
            runtime.export::<GetStatus>(b"D3DPERF_GetStatus\0"),
            runtime.export::<QueryRepeatFrame>(b"D3DPERF_QueryRepeatFrame\0"),
            runtime.export::<VoidEvent>(b"D3DPERF_SetMarker\0"),
            runtime.export::<SetOptions>(b"D3DPERF_SetOptions\0"),
            runtime.export::<VoidEvent>(b"D3DPERF_SetRegion\0"),
        )
    };
    let (
        Some(begin),
        Some(end),
        Some(status),
        Some(repeat),
        Some(marker),
        Some(options),
        Some(region),
    ) = (begin, end, status, repeat, marker, options, region)
    else {
        eprintln!("skipped: one or more D3DPERF exports are unavailable");
        return;
    };

    let marker_name = ['k' as u16, 'z' as u16, '-' as u16, 'm' as u16, 0];
    let event_name = ['k' as u16, 'z' as u16, '-' as u16, 'e' as u16, 0];
    let color = 0xff00_4080;

    // SAFETY: all strings are static NUL-terminated UTF-16 strings. D3DPERF
    // accepts zero options and these calls have no device/context precondition.
    unsafe {
        options(0);
        marker(color, marker_name.as_ptr());
        region(color, marker_name.as_ptr());
    }
    // SAFETY: begin/end are balanced in this thread.
    let begin_level = unsafe { begin(color, event_name.as_ptr()) };
    // D3DPERF returns -1 when no instrumentation consumer is attached; that
    // detached state is the normal state for these integration tests.
    assert!(
        begin_level >= -1,
        "D3DPERF_BeginEvent returned {begin_level}"
    );
    // SAFETY: EndEvent is exported for the same instrumentation API. It also
    // reports -1 rather than failing when no consumer is attached.
    let end_level = unsafe { end() };
    assert!(end_level >= -1, "D3DPERF_EndEvent returned {end_level}");

    // SAFETY: these query exports take no inputs and are pure instrumentation state.
    let repeat_frame = unsafe { repeat() };
    assert!(
        repeat_frame == 0 || repeat_frame == 1,
        "D3DPERF_QueryRepeatFrame returned {repeat_frame}"
    );
    // SAFETY: same as above; every DWORD bit pattern is a valid status value.
    let _status_bits = unsafe { status() };
}
