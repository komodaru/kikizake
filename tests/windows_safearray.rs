#![cfg(all(windows, target_arch = "x86"))]

use std::ptr::null_mut;

#[repr(C)]
#[derive(Clone, Copy)]
struct Bound {
    len: u32,
    low: i32,
}

#[repr(C)]
struct Header {
    dims: u16,
    features: u16,
    size: u32,
    locks: u32,
    data: *mut i32,
}

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SafeArrayCreate(tag: u16, dims: u32, bounds: *mut Bound) -> *mut Header;
    fn SafeArrayGetDim(a: *mut Header) -> u32;
    fn SafeArrayGetElemsize(a: *mut Header) -> u32;
    fn SafeArrayGetVartype(a: *mut Header, tag: *mut u16) -> i32;
    fn SafeArrayGetLBound(a: *mut Header, dim: u32, out: *mut i32) -> i32;
    fn SafeArrayGetUBound(a: *mut Header, dim: u32, out: *mut i32) -> i32;
    fn SafeArrayPutElement(a: *mut Header, index: *mut i32, value: *mut i32) -> i32;
    fn SafeArrayGetElement(a: *mut Header, index: *mut i32, value: *mut i32) -> i32;
    fn SafeArrayAccessData(a: *mut Header, data: *mut *mut i32) -> i32;
    fn SafeArrayUnaccessData(a: *mut Header) -> i32;
    fn SafeArrayRedim(a: *mut Header, bound: *mut Bound) -> i32;
    fn SafeArrayLock(a: *mut Header) -> i32;
    fn SafeArrayUnlock(a: *mut Header) -> i32;
    fn SafeArrayPtrOfIndex(a: *mut Header, index: *mut i32, out: *mut *mut i32) -> i32;
    fn SafeArrayCopy(a: *mut Header, copy: *mut *mut Header) -> i32;
    fn SafeArrayDestroy(a: *mut Header) -> i32;
}

#[test]
fn dimensions_storage_and_locks() {
    let bounds = [Bound { len: 2, low: -3 }, Bound { len: 3, low: 7 }, Bound { len: 5, low: -1 }];
    for n in 1..=3 {
        let mut input = bounds;
        let axes = &bounds[..n];
        let len = axes.iter().map(|b| b.len as usize).product::<usize>();
        let mut entries = Vec::new();
        for offset in 0..len {
            let mut index = [0; 3];
            let mut rest = offset;
            let mut rank = 0;
            // The first coordinate varies fastest in memory, the last in insertion order.
            for (i, b) in axes.iter().enumerate() {
                let digit = rest % b.len as usize;
                rest /= b.len as usize;
                index[i] = b.low + digit as i32;
                rank = rank * b.len as i32 + digit as i32;
            }
            entries.push((index, 101 + rank));
        }
        let expected: Vec<_> = entries.iter().map(|e| e.1).collect();
        // SAFETY: VT_I4 uses four-byte elements. Every index is within the supplied
        // bounds. Raw views are used only while locked and released before destruction.
        unsafe {
            let a = SafeArrayCreate(3, n as u32, input.as_mut_ptr());
            assert!(!a.is_null());
            let mut tag = 0;
            assert_eq!(SafeArrayGetVartype(a, &raw mut tag), 0);
            assert_eq!((tag, SafeArrayGetDim(a), SafeArrayGetElemsize(a)), (3, n as u32, 4));
            for dim in 0..=n as u32 + 1 {
                let (mut lo, mut hi) = (77, 88);
                let l = SafeArrayGetLBound(a, dim, &raw mut lo).cast_unsigned();
                let h = SafeArrayGetUBound(a, dim, &raw mut hi).cast_unsigned();
                if dim == 0 || dim > n as u32 {
                    assert_eq!((l, h, lo, hi), (0x8002_000b, 0x8002_000b, 77, 88));
                } else {
                    let b = axes[dim as usize - 1];
                    assert_eq!((l, h, lo, hi), (0, 0, b.low, b.low + b.len as i32 - 1));
                }
            }
            let mut insertion = entries.clone();
            insertion.sort_by_key(|e| e.1);
            for (mut index, mut value) in insertion {
                assert_eq!(SafeArrayPutElement(a, index.as_mut_ptr(), &raw mut value), 0);
            }
            let (mut p, mut q) = (null_mut(), null_mut());
            assert_eq!(SafeArrayAccessData(a, &raw mut p), 0);
            assert_eq!(SafeArrayAccessData(a, &raw mut q), 0);
            assert!(!p.is_null() && p == q);
            assert_eq!((*a).locks, 2);
            let mut grow = Bound { len: 6, low: 2 };
            assert_eq!(SafeArrayRedim(a, &raw mut grow).cast_unsigned(), 0x8002_000d);
            assert_eq!(std::slice::from_raw_parts(p, len), expected);
            assert_eq!(SafeArrayUnaccessData(a), 0);
            assert_eq!(SafeArrayUnaccessData(a), 0);
            assert_eq!(SafeArrayLock(a), 0);
            for (i, (mut index, value)) in entries.into_iter().enumerate() {
                let mut read = 0;
                let mut at = null_mut();
                assert_eq!(SafeArrayGetElement(a, index.as_mut_ptr(), &raw mut read), 0);
                assert_eq!(SafeArrayPtrOfIndex(a, index.as_mut_ptr(), &raw mut at), 0);
                assert!(at == (*a).data.add(i));
                assert_eq!((read, *at, (*a).locks), (value, value, 1));
            }
            assert_eq!(SafeArrayUnlock(a), 0);
            let mut copy = null_mut();
            assert_eq!(SafeArrayCopy(a, &raw mut copy), 0);
            assert!(!copy.is_null() && copy != a);
            assert_eq!(SafeArrayDestroy(a), 0);
            assert_eq!(SafeArrayAccessData(copy, &raw mut p), 0);
            assert!(!p.is_null());
            assert_eq!(std::slice::from_raw_parts(p, len), expected);
            assert_eq!(SafeArrayUnaccessData(copy), 0);
            assert_eq!(SafeArrayDestroy(copy), 0);
        }
    }
}
