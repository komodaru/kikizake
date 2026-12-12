//! Word-level Direct3D contracts. The same assertions run on boundary values
//! in cargo test and on symbolic inputs under Kani.
use crate::model::d3d9draw::{Winding, color_write, culls};
use crate::model::d3d12::{E_INVALIDARG, Heap, S_FALSE, alloc, create_verdict};
use crate::resource_desc::Desc;

fn check_cull(mode: u32, x86: bool) {
    let cw = culls(mode, x86, Winding::Cw);
    let ccw = culls(mode, x86, Winding::Ccw);
    assert!(!culls(mode, x86, Winding::Flat));
    // NONE accepts both. Every other value must reject exactly one orientation.
    assert_eq!(cw ^ ccw, mode != 1);
    assert_eq!(cw, mode == 2 || (!x86 && !(1..=3).contains(&mode)));
}

fn check_channels(mask: u32, source: [u32; 4], dest: [u32; 4]) {
    let out = color_write(mask, source, dest);
    for i in 0..4 {
        let bits = 0u32.wrapping_sub((mask >> i) & 1);
        assert_eq!(out[i], (source[i] & bits) | (dest[i] & !bits));
    }
}

fn check_buffer_size(width: u32, alignment: u32) {
    let d = Desc { align: alignment, ..Desc::buffer(width) };
    let (size, unit) = alloc(&d).unwrap();
    assert_eq!(unit, 65536);
    if width == 0 || !matches!(alignment, 0 | 65536) {
        assert_eq!(size, u64::MAX);
    } else {
        // A multiple no more than one page minus one byte above the request
        // is the unique minimum. The top page ends beyond the 32-bit range.
        let w = u64::from(width);
        assert_eq!(size & 65535, 0);
        assert!(w <= size && size < w + 65536);
    }
}

fn check_buffer_creation(heap: u32, flags: u32, state: u32) {
    let d = Desc { flags, ..Desc::buffer(1) };
    // Buffers have no texture element or small-tile alignment.
    let got = create_verdict(Heap::of(heap), state, &d, true, false);
    const COMMON_FLAGS: u32 = 0x8 | 0x100 | 0x400;
    const GENERIC_READ: u32 = 1 | 2 | 0x40 | 0x80 | 0x200 | 0x800;
    const COPY_OR_RESOLVE_DEST: u32 = 0x400 | 0x1000;
    let accepted = match heap {
        1 | 5 => flags & !(COMMON_FLAGS | 1 | 4) == 0,
        2 => flags & !COMMON_FLAGS == 0 && state & !GENERIC_READ == 0,
        3 => flags & !COMMON_FLAGS == 0 && state & !COPY_OR_RESOLVE_DEST == 0,
        _ => false,
    };
    assert_eq!(got, if accepted { S_FALSE } else { E_INVALIDARG });
}

#[cfg(kani)]
#[kani::proof]
fn d3d9_cull_all_modes() {
    check_cull(kani::any(), kani::any());
}

#[cfg(kani)]
#[kani::proof]
fn d3d9_color_write_all_bits() {
    check_channels(kani::any(), kani::any(), kani::any());
}

#[cfg(kani)]
#[kani::proof]
fn d3d12_buffer_all_widths_and_alignments() {
    check_buffer_size(kani::any(), kani::any());
}

#[cfg(kani)]
#[kani::proof]
fn d3d12_buffer_all_heaps_flags_and_states() {
    check_buffer_creation(kani::any(), kani::any(), kani::any());
}

#[test]
fn direct3d_word_boundaries() {
    for word in (0..=255).chain([0xffff, 0x10000, 0x10001, 0x80000000, u32::MAX]) {
        check_cull(word, false);
        check_cull(word, true);
        check_channels(word, [0, 1, 2, 3], [u32::MAX, 5, 6, 7]);
        for alignment in [0, 1, 4096, 65536, 4194304, u32::MAX] {
            check_buffer_size(word, alignment);
        }
    }
    for heap in (0..=6).chain([u32::MAX]) {
        for flags in (0..=0x7ff).chain([u32::MAX]) {
            for state in (0..32).map(|i| 1u32 << i).chain([0, 0xac3, 0x1400, u32::MAX]) {
                check_buffer_creation(heap, flags, state);
            }
        }
    }
}
