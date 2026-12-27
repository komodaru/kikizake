#![cfg(all(windows, target_arch = "x86"))]

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn VarCyMulI4(a: i64, b: i32, out: *mut i64) -> i32;
    fn VarCyMulI8(a: i64, b: i64, out: *mut i64) -> i32;
    fn VarCyMul(a: i64, b: i64, out: *mut i64) -> i32;
}

fn nearest(n: u128, d: u128) -> u128 {
    let (q, r) = (n / d, n % d);
    q + u128::from(r * 2 > d || (r * 2 == d && q % 2 == 1))
}

fn multiply(a: i64, b: i64) -> (u32, i64) {
    let product = (i128::from(a) * i128::from(b)).unsigned_abs();
    if product == 0 {
        return (0, 0);
    }
    let unit = 1_u128 << product.ilog2().saturating_sub(63);
    let rounded = nearest(product, unit) * unit;
    let magnitude = (rounded / 10_000).max(1).ilog2();
    let scale = 1_u128 << 63_u32.saturating_sub(magnitude);
    let q = nearest(nearest(rounded * scale, 10_000), scale) as i128;
    let signed = if (a < 0) != (b < 0) { -q } else { q };
    match i64::try_from(signed) {
        Ok(value) => (0, value),
        Err(_) => (0x8002_000a, i64::MIN),
    }
}

#[test]
fn currency_product_precision() {
    let mut state = 17_u64;
    let mut differences = 0;
    let mut overflow = 0;
    for i in 0..4096_i64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut a = (state >> 1) as i64;
        if i & 1 == 1 {
            a = -a;
        }
        let mut b = (if i % 4 < 2 { 1 } else { -1 }) * (1 + (i * 7919) % 16000);
        if i < 4 {
            a = if i & 1 == 1 { i64::MIN } else { i64::MAX };
            b = if i < 2 { 9999 } else { 10000 };
        }
        let mut out = [123, 777, -123];
        // SAFETY: CY is a signed 64-bit scaled integer and the middle slot is writable.
        let hr = unsafe { VarCyMul(a, b, &raw mut out[1]) };
        let (status, value) = multiply(a, b);
        assert_eq!((hr.cast_unsigned(), out), (status, [123, value, -123]), "{a} * {b}");
        if hr != 0 {
            overflow += 1;
        } else {
            let p = (i128::from(a) * i128::from(b)).unsigned_abs();
            differences += usize::from(nearest(p, 10_000) != u128::from(value.unsigned_abs()));
        }
    }
    assert_eq!((overflow, differences), (335, 451));
}

#[test]
fn integer_multiplier_overflow() {
    let mut failures = [0; 2];
    let factors = [
        i64::MIN, i64::from(i32::MIN), -65537, -3, -2, -1, 0, 1, 2, 3, 65537,
        i64::from(i32::MAX), i64::MAX,
    ];
    for b in factors {
        let q = i64::MAX / b.saturating_abs().max(1);
        let inputs = [
            i64::MIN, i64::MIN + 1, -q - 1, -q, 1 - q, -15000, -1, 0, 1, 15000,
            q - 1, q, q.saturating_add(1), i64::MAX - 1, i64::MAX,
        ];
        for a in inputs {
            let product = i128::from(a) * i128::from(b);
            for seed in [-77, 77] {
                let mut out = [123, seed, -123];
                if let Ok(small) = i32::try_from(b) {
                    // SAFETY: the output points to the middle of three initialized CY slots.
                    let hr = unsafe { VarCyMulI4(a, small, &raw mut out[1]) };
                    let (status, value) = match i64::try_from(product) {
                        Ok(v) => (0, v),
                        Err(_) => {
                            failures[0] += 1;
                            (0x8002_000a, seed)
                        }
                    };
                    assert_eq!((hr.cast_unsigned(), out), (status, [123, value, -123]), "I4 {a} * {b}");
                }
                out[1] = seed;
                // SAFETY: the same writable CY slot is initialized again for the I8 call.
                let hr = unsafe { VarCyMulI8(a, b, &raw mut out[1]) };
                let magnitude = product.unsigned_abs();
                let (status, value) = if magnitude > i64::MAX as u128 {
                    failures[1] += 1;
                    (0x8002_000a, magnitude as i64)
                } else {
                    (0, product as i64)
                };
                assert_eq!((hr.cast_unsigned(), out), (status, [123, value, -123]), "I8 {a} * {b}");
            }
        }
    }
    assert_eq!(failures, [94, 144]);
}
