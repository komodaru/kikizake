#![cfg(all(windows, target_arch = "x86"))]

use std::ffi::c_void;
type Handle = *mut c_void;

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn SelectObject(dc: Handle, image: Handle) -> Handle;
    fn GetCurrentObject(dc: Handle, kind: u32) -> Handle;
    fn DeleteDC(dc: Handle) -> i32;
    fn CreateDIBSection(dc: Handle, info: *const u32, usage: u32, bits: *mut Handle,
                        section: Handle, offset: u32) -> Handle;
    fn CreateBitmapIndirect(info: *const Bitmap) -> Handle;
    fn SetBitmapBits(bitmap: Handle, size: u32, input: *const u8) -> i32;
    fn GdiFlush() -> i32;
    fn GetBitmapBits(bitmap: Handle, size: i32, out: *mut u8) -> i32;
    fn DeleteObject(object: Handle) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetLastError(code: u32);
    fn GetLastError() -> u32;
}

#[repr(C)]
struct Bitmap {
    kind: i32, width: i32, height: i32, stride: i32,
    planes: u16, depth: u16, bits: *mut u8,
}

struct Image(Handle);
impl Drop for Image {
    fn drop(&mut self) {
        // SAFETY: any selection guard is dropped before this bitmap.
        unsafe { DeleteObject(self.0); }
    }
}

struct Dc(Handle);
impl Drop for Dc {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns the memory DC.
        unsafe { DeleteDC(self.0); }
    }
}

struct Selected<'a> {
    dc: &'a Dc,
    image: &'a Image,
    previous: Handle,
}

impl Drop for Selected<'_> {
    fn drop(&mut self) {
        // SAFETY: the DC and both bitmaps outlive this guard.
        let replaced = unsafe { SelectObject(self.dc.0, self.previous) };
        if !std::thread::panicking() {
            assert!(replaced == self.image.0);
        }
    }
}

fn read_prefixes(image: &Image, data: &[u8], last: usize) {
    for n in 0..=last {
        let mut dst = [0xcc; 256];
        assert!(n <= dst.len());
        let size = i32::try_from(n).unwrap();
        // SAFETY: the image is live, the destination holds every requested byte.
        let (result, error) = unsafe {
            SetLastError(87);
            let result = GetBitmapBits(image.0, size, dst.as_mut_ptr());
            (result, GetLastError())
        };
        let count = n.min(data.len());
        assert_eq!((result, error), (i32::try_from(count).unwrap(), 87));
        assert_eq!(&dst[..count], &data[..count]);
        assert!(dst[count..].iter().all(|&x| x == 0xcc));
    }
}

#[test]
fn indirect_bitmap_word_rows() {
    let mut input = [0u8; 256];
    for depth in [1, 4, 8, 16, 24, 32] {
        for width in 1..=17 {
            for height in 1..=3 {
                let stride = ((width * depth + 15) / 16) * 2;
                let len = usize::try_from(stride * height).unwrap();
                for (i, x) in input.iter_mut().enumerate() {
                    *x = u8::try_from(i).unwrap().wrapping_add(1);
                }
                let expected = input;
                let desc = Bitmap {
                    kind: 0, width, height, stride, planes: 1,
                    depth: u16::try_from(depth).unwrap(), bits: input.as_mut_ptr(),
                };
                // SAFETY: all rows, including WORD padding, fit in input.
                assert!(len <= input.len());
                let raw = unsafe { CreateBitmapIndirect(&desc) };
                assert!(!raw.is_null());
                let image = Image(raw);
                input.fill(0xee);
                read_prefixes(&image, &expected[..len], len + 2);
                drop(image);
                for n in 0..=len + 2 {
                    input.fill(0xcc);
                    let desc = Bitmap { bits: input.as_mut_ptr(), ..desc };
                    // SAFETY: desc still points to the live input array.
                    let raw = unsafe { CreateBitmapIndirect(&desc) };
                    assert!(!raw.is_null());
                    let bitmap = Image(raw);
                    for (i, x) in input.iter_mut().enumerate() {
                        *x = u8::try_from(1 + i % 191).unwrap();
                    }
                    let count = n.min(len);
                    let mut dst = [0x55; 256];
                    let size = u32::try_from(n).unwrap();
                    assert!(n <= input.len());
                    // SAFETY: both arrays are large enough for the full bitmap.
                    let (written, error, read) = unsafe {
                        SetLastError(87);
                        let written = SetBitmapBits(bitmap.0, size, input.as_ptr());
                        let error = GetLastError();
                        let read = GetBitmapBits(bitmap.0, 256, dst.as_mut_ptr());
                        (written, error, read)
                    };
                    assert_eq!((written, error), (i32::try_from(count).unwrap(), 87));
                    assert_eq!(read, stride * height);
                    assert_eq!(&dst[..count], &input[..count]);
                    assert!(dst[count..len].iter().all(|&x| x == 0xcc));
                    assert!(dst[len..].iter().all(|&x| x == 0x55));
                }
            }
        }
    }
}

#[test]
fn dib_section_transfers_top_first_with_word_rows() {
    let null = std::ptr::null_mut();
    // SAFETY: NULL requests a new memory DC.
    let raw = unsafe { CreateCompatibleDC(null) };
    assert!(!raw.is_null());
    let dc = Dc(raw);
    for (depth, masks) in [
        (1usize, None), (4, None), (8, None), (16, None), (24, None), (32, None),
        (16, Some([0xf800, 0x07e0, 0x001f])),
        (16, Some([0x001f, 0x03e0, 0x7c00])),
        (32, Some([0xff0000, 0x00ff00, 0x0000ff])),
        (32, Some([0x0000ff, 0x00ff00, 0xff0000])),
    ] {
        for width in 1..=17 {
            let bytes = (width * depth).div_ceil(8);
            let stored = bytes.next_multiple_of(4);
            let returned = bytes.next_multiple_of(2);
            for height in 1..=3 {
                for top_down in [false, true] {
                    let h = i32::try_from(height).unwrap();
                    let mut info = [0u32; 266];
                    info[0] = 40;
                    info[1] = u32::try_from(width).unwrap();
                    info[2] = (if top_down { -h } else { h }).cast_unsigned();
                    info[3] = 1 | (u32::try_from(depth).unwrap() << 16);
                    if let Some(masks) = masks {
                        info[4] = 3;
                        info[10..13].copy_from_slice(&masks);
                    } else if depth <= 8 {
                        info[8] = 1 << depth;
                        for (i, entry) in info[10..10 + (1 << depth)].iter_mut().enumerate() {
                            *entry = u32::try_from(i).unwrap() * 0x010101;
                        }
                    }
                    let mut bits = null;
                    // SAFETY: the header is followed by room for 256 colors or three masks.
                    let raw = unsafe {
                        CreateDIBSection(dc.0, info.as_ptr(), 0, &raw mut bits, null, 0)
                    };
                    assert!(!raw.is_null());
                    let image = Image(raw);
                    assert!(!bits.is_null());
                    let mut expected = Vec::new();
                    {
                        // SAFETY: the unselected DIB owns height DWORD-aligned rows.
                        let rows = unsafe {
                            std::slice::from_raw_parts_mut(bits.cast::<u8>(), stored * height)
                        };
                        for (i, x) in rows.iter_mut().enumerate() {
                            *x = u8::try_from(1 + i % 191).unwrap();
                        }
                        for y in 0..height {
                            let start = stored * if top_down { y } else { height - y - 1 };
                            expected.extend_from_slice(&rows[start..start + returned]);
                        }
                    }
                    let last = stored * height + 2;
                    let write_prefixes = || {
                        let src = std::array::from_fn::<_, 256, _>(|i| {
                            u8::try_from(1 + i % 191).unwrap()
                        });
                        let storage = stored * height;
                        assert!(last <= src.len() && storage <= 256);
                        for n in 0..=last {
                            let count = n.min(returned * height);
                            let mut want = [0xcc; 256];
                            for (i, byte) in src[..count].iter().enumerate() {
                                let y = i / returned;
                                let row = if top_down { y } else { height - 1 - y };
                                want[row * stored + i % returned] = *byte;
                            }
                            let size = u32::try_from(n).unwrap();
                            // SAFETY: this thread owns the DIB and its full storage.
                            // Flush GDI before CPU access. No slice spans a GDI write.
                            unsafe {
                                assert_ne!(GdiFlush(), 0);
                                bits.cast::<u8>().write_bytes(0xcc, storage);
                                SetLastError(87);
                                let got = SetBitmapBits(image.0, size, src.as_ptr());
                                let error = GetLastError();
                                assert_eq!((got, error), (i32::try_from(count).unwrap(), 87));
                                assert_ne!(GdiFlush(), 0);
                                let actual = std::slice::from_raw_parts(bits.cast::<u8>(), storage);
                                assert_eq!(actual, &want[..storage]);
                            }
                        }
                    };
                    read_prefixes(&image, &expected, last);
                    {
                        // SAFETY: the DIB is live and not selected in another DC.
                        let previous = unsafe { SelectObject(dc.0, image.0) };
                        assert!(!previous.is_null());
                        let guard = Selected { dc: &dc, image: &image, previous };
                        // SAFETY: OBJ_BITMAP queries the live memory DC.
                        assert!(unsafe { GetCurrentObject(dc.0, 7) } == image.0);
                        read_prefixes(guard.image, &expected, last);
                    }
                    read_prefixes(&image, &expected, last);
                    write_prefixes();
                    // SAFETY: the first selection guard has restored the original bitmap.
                    let previous = unsafe { SelectObject(dc.0, image.0) };
                    assert!(!previous.is_null());
                    let _selected = Selected { dc: &dc, image: &image, previous };
                    write_prefixes();
                }
            }
        }
    }
}
