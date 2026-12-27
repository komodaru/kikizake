#![cfg(all(windows, target_arch = "x86"))]

#[repr(C, align(8))]
#[derive(Default)]
struct Vector {
    tag: u16,
    reserved: [u16; 3],
    count: u32,
    data: *mut std::ffi::c_void,
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(data: *mut std::ffi::c_void);
    fn PropVariantClear(value: *mut Vector) -> i32;
}

impl Drop for Vector {
    fn drop(&mut self) {
        // SAFETY: a zero-initialized or successfully constructed PROPVARIANT is owned here.
        unsafe { PropVariantClear(self); }
    }
}

macro_rules! extract {
    ($v:expr, $values:expr, $tag:expr, $dst:ty, $bulk:ident, $alloc:ident, $elem:ident) => {{
        #[link(name = "propsys")]
        unsafe extern "system" {
            fn $alloc(v: *const Vector, out: *mut *mut $dst, count: *mut u32) -> i32;
            fn $bulk(v: *const Vector, out: *mut $dst, cap: u32, count: *mut u32) -> i32;
            fn $elem(v: *const Vector, index: u32, out: *mut $dst) -> i32;
        }
        let same = $v.tag == (0x1000 | $tag);
        let mut original = [17 as $dst; 5];
        let mut ptr = original.as_mut_ptr();
        let mut count = 99;
        // SAFETY: both output slots are writable and the vector is live.
        let hr = unsafe { $alloc($v, &raw mut ptr, &raw mut count) };
        assert_eq!(hr.cast_unsigned(), if same { 0 } else { 0x8007_0057 });
        assert_eq!(original, [17; 5]);
        if same {
            assert_eq!(count, 5);
            assert!(!ptr.is_null());
            assert_ne!(ptr, original.as_mut_ptr());
            assert_ne!(ptr.cast(), $v.data);
            // SAFETY: success transfers five initialized elements to the caller.
            unsafe {
                let copy = std::slice::from_raw_parts_mut(ptr, 5);
                assert_eq!(copy, $values.map(|x| x as $dst));
                copy[0] = 42;
                CoTaskMemFree(ptr.cast());
            }
        } else {
            assert_eq!(count, 0);
            assert!(ptr.is_null());
        }
        for fill in [0x33, 0x55] {
            let seed = <$dst>::from_ne_bytes([fill; size_of::<$dst>()]);
            for cap in 0..=6 {
                let mut out = [seed; 10];
                let mut count = 99;
                // SAFETY: the vector remains live. Nine writable slots follow the first guard.
                let result = unsafe { $bulk($v, &raw mut out[1], cap, &raw mut count) };
                let status = if !same { 0x8007_0057 } else if cap < 5 { 0x8002_8016 } else { 0 };
                let mut expected = [seed; 10];
                if status == 0 {
                    expected[1..6].copy_from_slice(&$values.map(|x| x as $dst));
                }
                assert_eq!(result.cast_unsigned(), status, "{}", stringify!($bulk));
                assert_eq!(count, if status == 0 { 5 } else { 0 });
                assert_eq!(out, expected);
            }
            for (index, &x) in $values.iter().enumerate() {
                let mut out = seed;
                // SAFETY: the input contains five initialized elements and index is in bounds.
                let result = unsafe { $elem($v, index as u32, &raw mut out) };
                assert_eq!(result.cast_unsigned(), if same { 0 } else { 0x8007_0057 });
                assert_eq!(out, if same { x as $dst } else { 0 });
            }
        }
    }};
}

fn compare(v: &Vector, values: [i64; 5]) {
    extract!(v, values, 2, i16, PropVariantToInt16Vector, PropVariantToInt16VectorAlloc, PropVariantGetInt16Elem);
    extract!(v, values, 18, u16, PropVariantToUInt16Vector, PropVariantToUInt16VectorAlloc, PropVariantGetUInt16Elem);
    extract!(v, values, 3, i32, PropVariantToInt32Vector, PropVariantToInt32VectorAlloc, PropVariantGetInt32Elem);
    extract!(v, values, 19, u32, PropVariantToUInt32Vector, PropVariantToUInt32VectorAlloc, PropVariantGetUInt32Elem);
    extract!(v, values, 20, i64, PropVariantToInt64Vector, PropVariantToInt64VectorAlloc, PropVariantGetInt64Elem);
    extract!(v, values, 21, u64, PropVariantToUInt64Vector, PropVariantToUInt64VectorAlloc, PropVariantGetUInt64Elem);
}

macro_rules! source {
    ($src:ty, $tag:expr, $init:ident) => {{
        #[link(name = "propsys")]
        unsafe extern "system" {
            fn $init(data: *const $src, count: u32, value: *mut Vector) -> i32;
        }
        let other = if <$src>::MIN == 0 { [0, 1, 65535, 32768, 2] } else { [0, 1, -1, -32768, 2] };
        for values in [[0_i64, 1, 2, 3, 4], other] {
            let data = values.map(|x| <$src>::try_from(x).unwrap());
            let mut v = Vector::default();
            // SAFETY: data contains exactly five elements of the declared type.
            let hr = unsafe { $init(data.as_ptr(), 5, &raw mut v) };
            assert_eq!(hr, 0);
            assert_eq!((v.tag, v.count), (0x1000 | $tag, 5));
            compare(&v, values);
        }
    }};
}

#[test]
fn integer_vector_type_and_capacity() {
    assert_eq!(size_of::<Vector>(), 16);
    source!(i16, 2, InitPropVariantFromInt16Vector);
    source!(u16, 18, InitPropVariantFromUInt16Vector);
    source!(i32, 3, InitPropVariantFromInt32Vector);
    source!(u32, 19, InitPropVariantFromUInt32Vector);
    source!(i64, 20, InitPropVariantFromInt64Vector);
    source!(u64, 21, InitPropVariantFromUInt64Vector);
}
