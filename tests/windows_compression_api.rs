#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_UNSUPPORTED_TYPE, GetLastError};
use windows_sys::Win32::Storage::Compression::*;

fn payload() -> Vec<u8> {
    let mut data = Vec::with_capacity(128 * 1024);
    while data.len() < 128 * 1024 {
        let block = data.len() as u32;
        data.extend_from_slice(b"kikizake compression api coverage; ");
        data.extend_from_slice(&block.to_le_bytes());
        data.extend_from_slice(&(block.rotate_left(13) ^ 0x5a5a_a5a5).to_le_bytes());
    }
    data.truncate(128 * 1024);
    data
}

unsafe fn compress_payload(compressor: COMPRESSOR_HANDLE, data: &[u8]) -> Vec<u8> {
    unsafe {
        let warm = b"warm restart";
        let mut warm_out = vec![0u8; 1024];
        let mut warm_size = 0usize;
        assert_ne!(
            Compress(
                compressor,
                warm.as_ptr().cast(),
                warm.len(),
                warm_out.as_mut_ptr().cast(),
                warm_out.len(),
                &mut warm_size,
            ),
            0
        );
        assert_ne!(ResetCompressor(compressor), 0);

        let mut required = 0usize;
        assert_eq!(
            Compress(
                compressor,
                data.as_ptr().cast(),
                data.len(),
                ptr::null_mut(),
                0,
                &mut required,
            ),
            0
        );
        assert_eq!(GetLastError(), ERROR_INSUFFICIENT_BUFFER);
        assert!(required > 0);
        let mut compressed = vec![0u8; required];
        let mut compressed_size = 0usize;
        assert_ne!(
            Compress(
                compressor,
                data.as_ptr().cast(),
                data.len(),
                compressed.as_mut_ptr().cast(),
                compressed.len(),
                &mut compressed_size,
            ),
            0
        );
        assert!(compressed_size > 0 && compressed_size <= compressed.len());
        compressed.truncate(compressed_size);
        compressed
    }
}

#[test]
fn compression_buffer_round_trips_all_algorithms() {
    let data = payload();
    for algorithm in [
        COMPRESS_ALGORITHM_MSZIP,
        COMPRESS_ALGORITHM_XPRESS,
        COMPRESS_ALGORITHM_XPRESS_HUFF,
        COMPRESS_ALGORITHM_LZMS,
    ] {
        unsafe {
            let mut compressor = ptr::null_mut();
            assert_ne!(CreateCompressor(algorithm, ptr::null(), &mut compressor), 0);
            assert!(!compressor.is_null());
            let mut decompressor = ptr::null_mut();
            assert_ne!(CreateDecompressor(algorithm, ptr::null(), &mut decompressor), 0);
            assert!(!decompressor.is_null());

            let compressed = compress_payload(compressor, &data);
            assert_ne!(compressed.as_slice(), data.as_slice());

            assert_ne!(ResetDecompressor(decompressor), 0);
            let mut required = 0usize;
            assert_eq!(
                Decompress(
                    decompressor,
                    compressed.as_ptr().cast(),
                    compressed.len(),
                    ptr::null_mut(),
                    0,
                    &mut required,
                ),
                0
            );
            assert_eq!(GetLastError(), ERROR_INSUFFICIENT_BUFFER);
            assert_eq!(required, data.len());
            let mut output = vec![0u8; required];
            let mut output_size = 0usize;
            assert_ne!(
                Decompress(
                    decompressor,
                    compressed.as_ptr().cast(),
                    compressed.len(),
                    output.as_mut_ptr().cast(),
                    output.len(),
                    &mut output_size,
                ),
                0
            );
            assert_eq!(output_size, data.len());
            assert_eq!(output, data);

            assert_ne!(ResetDecompressor(decompressor), 0);
            let mut second = vec![0u8; data.len()];
            let mut second_size = 0usize;
            assert_ne!(
                Decompress(
                    decompressor,
                    compressed.as_ptr().cast(),
                    compressed.len(),
                    second.as_mut_ptr().cast(),
                    second.len(),
                    &mut second_size,
                ),
                0
            );
            assert_eq!(second, data);

            assert_ne!(CloseDecompressor(decompressor), 0);
            assert_ne!(CloseCompressor(compressor), 0);
        }
    }
}

#[test]
fn compression_information_classes_follow_algorithm_and_mode() {
    unsafe {
        for algorithm in [COMPRESS_ALGORITHM_XPRESS, COMPRESS_ALGORITHM_XPRESS_HUFF] {
            let mut compressor = ptr::null_mut();
            assert_ne!(CreateCompressor(algorithm, ptr::null(), &mut compressor), 0);
            let mut level = 99u32;
            assert_ne!(
                QueryCompressorInformation(
                    compressor,
                    COMPRESS_INFORMATION_CLASS_LEVEL,
                    (&raw mut level).cast(),
                    std::mem::size_of::<u32>(),
                ),
                0
            );
            assert_eq!(level, 0);
            level = 1;
            assert_ne!(
                SetCompressorInformation(
                    compressor,
                    COMPRESS_INFORMATION_CLASS_LEVEL,
                    (&raw const level).cast(),
                    std::mem::size_of::<u32>(),
                ),
                0
            );
            level = 99;
            assert_ne!(
                QueryCompressorInformation(
                    compressor,
                    COMPRESS_INFORMATION_CLASS_LEVEL,
                    (&raw mut level).cast(),
                    std::mem::size_of::<u32>(),
                ),
                0
            );
            assert_eq!(level, 1);
            assert_ne!(CloseCompressor(compressor), 0);
        }

        let mut lzms = ptr::null_mut();
        assert_ne!(
            CreateCompressor(COMPRESS_ALGORITHM_LZMS | COMPRESS_RAW, ptr::null(), &mut lzms),
            0
        );
        let mut block_size = 0u32;
        assert_ne!(
            QueryCompressorInformation(
                lzms,
                COMPRESS_INFORMATION_CLASS_BLOCK_SIZE,
                (&raw mut block_size).cast(),
                std::mem::size_of::<u32>(),
            ),
            0
        );
        assert_ne!(block_size, 0);
        block_size = 64 * 1024;
        assert_ne!(
            SetCompressorInformation(
                lzms,
                COMPRESS_INFORMATION_CLASS_BLOCK_SIZE,
                (&raw const block_size).cast(),
                std::mem::size_of::<u32>(),
            ),
            0
        );
        block_size = 0;
        assert_ne!(
            QueryCompressorInformation(
                lzms,
                COMPRESS_INFORMATION_CLASS_BLOCK_SIZE,
                (&raw mut block_size).cast(),
                std::mem::size_of::<u32>(),
            ),
            0
        );
        assert_eq!(block_size, 64 * 1024);
        assert_ne!(CloseCompressor(lzms), 0);

        let mut decompressor = ptr::null_mut();
        assert_ne!(
            CreateDecompressor(COMPRESS_ALGORITHM_LZMS | COMPRESS_RAW, ptr::null(), &mut decompressor),
            0
        );
        let mut information = 0u32;
        assert_eq!(
            QueryDecompressorInformation(
                decompressor,
                COMPRESS_INFORMATION_CLASS_BLOCK_SIZE,
                (&raw mut information).cast(),
                std::mem::size_of::<u32>(),
            ),
            0
        );
        assert_eq!(GetLastError(), ERROR_UNSUPPORTED_TYPE);
        information = 64 * 1024;
        assert_eq!(
            SetDecompressorInformation(
                decompressor,
                COMPRESS_INFORMATION_CLASS_BLOCK_SIZE,
                (&raw const information).cast(),
                std::mem::size_of::<u32>(),
            ),
            0
        );
        assert_eq!(GetLastError(), ERROR_UNSUPPORTED_TYPE);
        assert_ne!(CloseDecompressor(decompressor), 0);
    }
}
