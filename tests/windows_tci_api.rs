//! TCI_SRCFONTSIG takes two DWORDs. The input is synthetic and needs no font.
#![cfg(all(windows, target_arch = "x86"))]

#[link(name = "gdi32")]
unsafe extern "system" {
    fn TranslateCharsetInfo(source: *const u32, info: *mut [u32; 8], flags: u32) -> i32;
}

// (code page bit, charset, ACP) from the single-bit calls in tci-32.
const MAPPINGS: [(u32, u32, u32); 17] = [
    (0, 0, 1252), (1, 238, 1250), (2, 204, 1251), (3, 161, 1253),
    (4, 162, 1254), (5, 177, 1255), (6, 178, 1256), (7, 186, 1257),
    (8, 163, 1258), (16, 222, 874), (17, 128, 932), (18, 134, 936),
    (19, 129, 949), (20, 136, 950), (21, 130, 1361), (26, 254, 65001),
    (31, 2, 42),
];

#[test]
fn signature_subsets_and_output_preservation() {
    let check = |mask: u64, fill: u32| {
        let bytes = mask.to_le_bytes();
        let low = u32::from_le_bytes(bytes[..4].try_into().unwrap());
        let high = u32::from_le_bytes(bytes[4..].try_into().unwrap());
        let source = [low, high];
        let mut info = [fill; 8];
        // SAFETY: source is a readable DWORD pair. CHARSETINFO has two UINTs
        // and a FONTSIGNATURE of four USB and two CSB DWORDs, all aligned.
        let result = unsafe { TranslateCharsetInfo(source.as_ptr(), &mut info, 3) };
        let expected = MAPPINGS.iter().find(|&&(bit, _, _)| mask == 1u64 << bit);
        if let Some(&(_, charset, acp)) = expected {
            assert_eq!(result, 1, "{mask:016x}");
            assert_eq!(info, [charset, acp, 0, 0, 0, 0, low, high], "{mask:016x}");
        } else {
            assert_eq!(result, 0, "{mask:016x}");
            assert_eq!(info, [fill; 8], "{mask:016x}");
        }
    };
    for subset in 0..(1u32 << MAPPINGS.len()) {
        let mut mask = 0u64;
        for (index, &(bit, _, _)) in MAPPINGS.iter().enumerate() {
            if subset & (1 << index) != 0 {
                mask |= 1u64 << bit;
            }
        }
        check(mask, 0xa5a5_a5a5);
    }
    for bit in 0..64 {
        let one = 1u64 << bit;
        for mask in [one, !one, one | (1 << 17)] {
            check(mask, 0x5555_5555);
            check(mask, 0xaaaa_aaaa);
        }
    }
    for width in 4..=60 {
        for step in (1..64).step_by(2) {
            for start in 0..64 {
                let mask = (0..width).fold(0u64, |m, j| m | (1u64 << ((start + j * step) % 64)));
                check(mask, 0x5a5a_5a5a);
            }
        }
    }
}
