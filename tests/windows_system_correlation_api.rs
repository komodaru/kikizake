#![cfg(windows)]

use std::ptr;

use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::STATUS_INVALID_PARAMETER;
use windows_sys::Win32::System::CorrelationVector::{
    RtlExtendCorrelationVector, RtlIncrementCorrelationVector, RtlInitializeCorrelationVector,
    RtlValidateCorrelationVector, CORRELATION_VECTOR, RTL_CORRELATION_VECTOR_V1_PREFIX_LENGTH,
    RTL_CORRELATION_VECTOR_V2_PREFIX_LENGTH,
};

fn vector_text(vector: &CORRELATION_VECTOR) -> String {
    let bytes: Vec<u8> = vector.Vector.iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8(bytes).unwrap_or_default()
}

#[test]
fn correlation_vectors_initialize_validate_increment_and_extend() {
    unsafe {
        let guid = GUID::from_u128(0x01234567_89ab_cdef_0011_223344556677);
        let mut vector = CORRELATION_VECTOR::default();

        assert_eq!(
            RtlInitializeCorrelationVector(&raw mut vector, 2, ptr::null()),
            STATUS_INVALID_PARAMETER as u32
        );
        assert_eq!(RtlInitializeCorrelationVector(&raw mut vector, 2, &raw const guid), 0);
        assert_eq!(vector.Version, 2);
        let initial = vector_text(&vector);
        assert_eq!(initial.len(), RTL_CORRELATION_VECTOR_V2_PREFIX_LENGTH as usize + 2);
        assert!(initial.ends_with(".0"));
        assert_eq!(RtlValidateCorrelationVector(&raw const vector), 0);

        assert_eq!(RtlIncrementCorrelationVector(&raw mut vector), 0);
        assert!(vector_text(&vector).ends_with(".1"));
        assert_eq!(RtlExtendCorrelationVector(&raw mut vector), 0);
        assert!(vector_text(&vector).ends_with(".1.0"));
        assert_eq!(RtlValidateCorrelationVector(&raw const vector), 0);

        assert_eq!(RtlInitializeCorrelationVector(&raw mut vector, 1, &raw const guid), 0);
        assert_eq!(vector.Version, 1);
        let v1 = vector_text(&vector);
        assert_eq!(v1.len(), RTL_CORRELATION_VECTOR_V1_PREFIX_LENGTH as usize + 2);
        assert!(v1.ends_with(".0"));
        assert_eq!(RtlValidateCorrelationVector(&raw const vector), 0);
    }
}
