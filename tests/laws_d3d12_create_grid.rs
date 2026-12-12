//! Separate finite models for D3D12 resource creation. Each sweep holds
//! unrelated fields at known legal values, then checks the complete
//! verdict through the API model on both texture-capable heap types.
use kikizake::{
    model::d3d12::{E_INVALIDARG, E_NOTIMPL, Heap, Hr, S_FALSE, create_hr, footprints},
    resource_desc::Desc,
};

fn check(d: Desc, state: u32, expected: Hr) {
    for heap in [Heap::Default, Heap::GpuUpload] {
        assert_eq!(create_hr(heap, state, &d).unwrap(), expected, "{heap:?} {state:x} {d:?}");
    }
}
fn verdict(ok: bool) -> Hr {
    if ok { S_FALSE } else { E_INVALIDARG }
}

/// Dimensions and extents spanning all three limits. A 2D array, a
/// second mip, or a second sample removes the single-2D exception.
/// Validation is observed through creation and the layout results.
#[test]
fn texture_size_limits() {
    let sizes = [0, 1, 2, 2047, 2048, 2049, 16383, 16384, 16385, 8388607, 8388608, 8388609, u32::MAX];
    for dim in (0..=6).chain([u32::MAX]) {
        for &w in &sizes {
            for &h in &sizes {
                for d in [0, 1, 2, 2048, 2049] {
                    for mips in 0..=2 {
                        for samples in 1..=2 {
                            let mut desc = Desc::tex(dim, w, h, d, mips, 28);
                            desc.samples = samples;
                            desc.flags = 1;
                            let limit = match dim {
                                2 if h == 1 => 16384,
                                3 if d == 1 && mips <= 1 && samples == 1 => 1 << 23,
                                3 => 16384,
                                4 => 2048,
                                _ => 0,
                            };
                            let ok = (1..=limit).contains(&w)
                                && (1..=limit).contains(&h)
                                && (1..=2048).contains(&d)
                                && (samples == 1 || dim == 3 && mips == 1);
                            check(desc, 0, verdict(ok));
                            let (out, total) = footprints(0, 1, 0, &desc).unwrap();
                            assert_eq!(total != u64::MAX, ok, "{desc:?}");
                            assert_eq!(out[0].1, if ok { 28 } else { u32::MAX });
                        }
                    }
                }
            }
        }
    }
}

/// All UINT16 mip counts and all UINT16 single-sample qualities at
/// one texel. Neither field truncates the set of acceptable inputs.
#[test]
fn excess_mips_and_single_sample_quality() {
    for dim in 2..=4 {
        let d = Desc::tex(dim, 1, 1, 1, 1, 28);
        for i in 0..=65535 {
            check(Desc { mips: i, ..d }, 0, S_FALSE);
            check(Desc { quality: i, ..d }, 0, S_FALSE);
        }
        check(Desc { quality: u32::MAX, ..d }, 0, S_FALSE);
    }
}

/// Every 11-bit resource flag set and each extra bit. Separate color,
/// depth-only and dual-use formats force both target checks.
#[test]
fn flags_and_target_families() {
    for (fmt, color, depth) in [(28, true, false), (45, false, true), (40, true, true), (71, false, false)] {
        let d = Desc::tex(3, 16, 16, 1, 1, fmt);
        let allowed: Vec<_> = (0..128)
            .map(|set| {
                [1, 2, 4, 8, 32, 256, 1024]
                    .iter()
                    .enumerate()
                    .filter_map(|(i, bit)| (set & (1 << i) != 0).then_some(*bit))
                    .sum::<u32>()
            })
            .collect();
        for flags in (0..2048).chain((11..32).map(|bit| 1 << bit)) {
            let target = match flags & 15 {
                0 | 4 => true,
                1 | 5 => color,
                2 | 10 => depth,
                _ => false,
            };
            check(Desc { flags, ..d }, 0, verdict(allowed.contains(&flags) && target));
        }
    }
}

/// Cross alignment, layout, quality, samples and mip count on a small
/// RGBA8 texture. Include every supported sample count and its neighbors.
#[test]
fn alignment_and_multisampling() {
    for flags in [0, 1, 5, 33] {
        for align in [0, 1, 4095, 4096, 4097, 65535, 65536, 65537, 4194304] {
            for samples in 0..=17 {
                for quality in [0, 1, u32::MAX] {
                    for mips in 0..=2 {
                        for layout in [0, 1, 2, 3, 4, u32::MAX] {
                            let d =
                                Desc { flags, align, samples, quality, layout, ..Desc::tex(3, 16, 16, 1, mips, 28) };
                            let ok = match samples {
                                1 => {
                                    matches!(layout, 0 | 2 | 3)
                                        && (matches!(align, 0 | 65536) || align == 4096 && flags & 1 == 0)
                                }
                                2 | 4 | 8 | 16 => {
                                    matches!(layout, 0 | 2)
                                        && matches!(quality, 0 | u32::MAX)
                                        && mips == 1
                                        && matches!(flags, 1 | 5)
                                        && matches!(align, 0 | 65536 | 4194304)
                                }
                                _ => false,
                            };
                            check(d, 0, if layout == u32::MAX { E_NOTIMPL } else { verdict(ok) });
                        }
                    }
                }
            }
        }
    }
}

/// Dimension families for each 8-bit format number. Separately cross
/// all two-plane formats, 4:2:2 formats and controls with each layout,
/// odd/even widths and heights, array sizes and mip counts.
#[test]
fn dimensions_planes_and_swizzle_restrictions() {
    for fmt in 0..=255 {
        for dim in 2..=4 {
            let takes = match fmt {
                19..=22 | 40 | 44..=47 | 55 => dim != 4,
                70..=84 | 94..=99 => dim != 2,
                89 | 100..=109 | 113 | 114 => dim == 3,
                1..=65 | 67..=69 | 85..=93 | 115 | 191 => true,
                _ => false,
            };
            check(Desc::tex(dim, 8, 1 + 7 * u32::from(dim != 2), 1, 1, fmt), 0, verdict(takes));
        }
    }
    for fmt in (19..=22).chain(44..=47).chain(103..=109).chain([28, 40, 55]) {
        for layout in 0..=3 {
            for w in 1..=6 {
                for h in 1..=6 {
                    for size in 1..=3 {
                        for mips in 0..=3 {
                            let d = Desc { layout, ..Desc::tex(3, w, h, size, mips, fmt) };
                            let shape = match fmt {
                                103..=106 => mips == 1 && w % 2 == 0 && h % 2 == 0,
                                107..=109 => mips == 1 && w % 2 == 0,
                                _ => true,
                            };
                            let layout_ok = match layout {
                                0 | 3 => true,
                                2 => size == 1 && matches!(fmt, 28 | 40 | 55 | 107..=109),
                                _ => false,
                            };
                            check(d, 0, verdict(shape && layout_ok));
                        }
                    }
                }
            }
        }
    }
}

/// All single and paired state bits, all unions of read states, all
/// 16-bit low words and GENERIC_READ. Test each combination on color,
/// render-target, unordered-access, depth and simultaneous textures.
#[test]
fn texture_read_and_write_states() {
    for flags in [0, 1, 2, 4, 5, 32] {
        let d = Desc { flags, ..Desc::tex(3, 8, 8, 1, 1, if flags == 2 { 45 } else { 28 }) };
        let mut reads = vec![6, 7, 11, 13, 16, 18, 21, 24];
        let mut writes = vec![10, 12, 17, 19, 23];
        if flags & 2 != 0 {
            reads.push(5);
            writes.push(4);
        }
        if flags & 1 != 0 {
            writes.push(2);
        }
        if flags & 4 != 0 {
            writes.push(3);
        }
        let mut ok = std::collections::BTreeSet::from([0_u32]);
        for i in reads {
            let more: Vec<_> = ok.iter().map(|v| v + (1 << i)).collect();
            ok.extend(more);
        }
        let valid_reads = ok.clone();
        for i in writes {
            ok.insert(1 << i);
        }
        ok.insert(0xac3);
        let pairs = (0..32).flat_map(|i| (0..=i).map(move |j| 1 << i | 1 << j));
        for state in (0..=65535).chain(pairs).chain(valid_reads).chain([u32::MAX]) {
            let legal = if flags == 32 { state != 1 << 22 } else { ok.contains(&state) };
            check(d, state, verdict(legal));
        }
    }
}
