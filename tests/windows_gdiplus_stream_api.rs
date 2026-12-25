#![cfg(windows)]

mod native {
    pub mod gdiplus;
    pub mod gdiplus_stream;
}

use std::ptr;
use std::sync::atomic::Ordering;

use native::gdiplus::{PNG48, fixture, ok};
use native::gdiplus_stream::{exercise_iimagebytes, memory_image_stream, release_stream};
use windows_sys::Win32::Graphics::GdiPlus as gp;

#[test]
fn gdiplus_custom_stream_and_image_bytes_contract_executes() {
    let _f = fixture();
    unsafe {
        let (stream, counters) = memory_image_stream(&PNG48);
        let mut image = ptr::null_mut();
        ok(
            gp::GdipLoadImageFromStream(stream, &mut image),
            "GdipLoadImageFromStream custom stream",
        );
        gp::GdipDisposeImage(image);

        let (bitmap_stream, bitmap_counters) = memory_image_stream(&PNG48);
        let mut bitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromStream(bitmap_stream, &mut bitmap),
            "GdipCreateBitmapFromStream custom stream",
        );
        gp::GdipDisposeImage(bitmap.cast());

        let (count, first) = exercise_iimagebytes(stream);
        assert_eq!((count, first), (PNG48.len() as u32, 0x89));
        assert_eq!(counters.count_bytes_calls.load(Ordering::SeqCst), 1);
        assert_eq!(counters.lock_bytes_calls.load(Ordering::SeqCst), 1);
        assert_eq!(counters.unlock_bytes_calls.load(Ordering::SeqCst), 1);
        assert_eq!(bitmap_counters.count_bytes_calls.load(Ordering::SeqCst), 0);
        release_stream(stream);
        release_stream(bitmap_stream);
    }
}
