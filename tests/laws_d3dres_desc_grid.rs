//! D3D10, 10.1 and 11 resource validation on independent finite grids.
use kikizake::model::d3dres::{
    Desc, Dev, E_INVALIDARG, E_OUTOFMEMORY, allocation_refused, check_desc, check_view_with, check_with, create_refused, facts, texture2d_bytes, view_facts,
};

const DEVICES: [Dev; 3] = [Dev::D10, Dev::D101(0xa100), Dev::D11(0xb000)];
const RGBA: Desc =
    Desc { dim: 2, w: 16, h: 16, da: 1, mips: 1, fmt: 28, usage: 0, bind: 8, cpu: 0, misc: 0, count: 1, q: 0 };

/// A default RGBA8 texture at each feature-level boundary. Enumerate
/// dimension, extent, array/depth and mip requests, including sign-bit
/// widths. Only a single 2D level and slice get the larger limit.
#[test]
fn texture_size_boundaries() {
    let sizes = [0, 1, 2, 2048, 2049, 8192, 8193, 16384, 16385, 8388608, 8388609, 0x7fffffff, 0x80000000, u32::MAX];
    for dev in DEVICES {
        let (limit, array) = if dev.d3d11() { (16384, 2048) } else { (8192, 512) };
        for dim in 1..=3 {
            let fx = facts(dev, &Desc { dim, ..RGBA });
            for &w in &sizes {
                for &h in &sizes {
                    if dim == 1 && h != 1 {
                        continue;
                    }
                    for da in [0, 1, 2, 512, 513, 2048, 2049, 1 << 31] {
                        for mips in 0..=3 {
                            let d = Desc { dim, w, h, da, mips, ..RGBA };
                            let (edge, slices) = match dim {
                                3 => (2048, 2048),
                                2 if da == 1 && mips == 1 => (1 << 23, 1),
                                _ => (limit, array),
                            };
                            let valid =
                                (1..=edge).contains(&w) && (1..=edge).contains(&h) && (1..=slices).contains(&da);
                            let largest = if dim == 3 { w.max(h).max(da) } else { w.max(h) };
                            let levels = (0..32).filter(|i| 1_u32 << i <= largest).count() as u32;
                            let want = if valid && mips <= levels {
                                Ok(Desc { mips: if mips == 0 { levels } else { mips }, ..d })
                            } else {
                                Err(E_INVALIDARG)
                            };
                            assert_eq!(check_with(dev, &d, false, &fx), want, "{dev:?} {d:?}");
                        }
                    }
                }
            }
        }
    }
}

/// Every 1..32 width and height packs exactly into the requested
/// BC block or paired-texel grid iff its two axes are divisible.
#[test]
fn block_grid_top_level() {
    for dev in DEVICES {
        for fmt in 68..=84 {
            let fx = facts(dev, &Desc { fmt, ..RGBA });
            for w in 1..=32 {
                for h in 1..=32 {
                    let d = Desc { fmt, w, h, ..RGBA };
                    let legal = if fmt <= 69 { w % 2 == 0 } else { w % 4 == 0 && h % 4 == 0 };
                    let want = if legal { Ok(d) } else { Err(E_INVALIDARG) };
                    assert_eq!(check_with(dev, &d, false, &fx), want, "{dev:?} {d:?}");
                }
            }
        }
    }
}

/// Cross usage, initial data, color bindings and CPU access on a
/// single subresource. Then exercise the distinction between a legal
/// description and actual creation for a CPU-readable render target.
#[test]
fn usage_access_and_creation() {
    for dev in DEVICES {
        for bind in [0, 8, 32, 40] {
            for cpu in [0, 65536, 131072, 196608, 1, u32::MAX] {
                for usage in [0, 1, 2, 3, 4, u32::MAX] {
                    for init in [true, false] {
                        let d = Desc { bind, cpu, usage, ..RGBA };
                        let legal = match usage {
                            0 => matches!(cpu, 0 | 65536 | 131072 | 196608),
                            1 => bind == 8 && init && cpu == 0,
                            2 => bind == 8 && cpu == 65536,
                            3 | u32::MAX => bind == 0 && matches!(cpu, 65536 | 131072 | 196608),
                            _ => false,
                        };
                        assert_eq!(
                            check_desc(dev, &d, init).unwrap(),
                            if legal { Ok(d) } else { Err(E_INVALIDARG) },
                            "{dev:?} {d:?}"
                        );
                    }
                }
            }
        }
        for dim in 1..=2 {
            for mips in 1..=5 {
                for da in 1..=16 {
                    for bind in [8, 32, 40] {
                        for cpu in [0, 65536, 131072, 196608] {
                            let d = Desc { dim, h: if dim == 1 { 1 } else { 16 }, mips, da, bind, cpu, ..RGBA };
                            assert_eq!(check_desc(dev, &d, false).unwrap(), Ok(d));
                            let refuses = dev.d3d11() && dim == 2 && da * mips > 1 && bind != 8 && cpu >= 131072;
                            assert_eq!(create_refused(dev, &d), refuses.then_some(E_INVALIDARG));
                        }
                    }
                }
            }
        }
    }
}

/// WARP's measured one-subresource allocation ceiling: format bytes, row
/// alignment, multisample multiplication and the final 64 KiB alignment all
/// count. x86-64 refuses exactly 4 GiB; x86 takes the middle of its unstable
/// address-space zone.
#[test]
fn big_texture_creation_bytes() {
    let dev = Dev::D11(0xb000);
    let d = |w, h, fmt, count| Desc { w, h, fmt, count, ..RGBA };
    assert_eq!(texture2d_bytes(&d(32768, 32767, 28, 1)), 0xfffe0000);
    assert_eq!(texture2d_bytes(&d(16384, 65535, 28, 1)), 0xffff0000);
    assert_eq!(texture2d_bytes(&d(32768, 32768, 28, 1)), 0x1_0000_0000);
    assert_eq!(texture2d_bytes(&d(48841, 87931, 61, 1)), 0x1_0000_0000);
    assert_eq!(texture2d_bytes(&d(4096, 16383, 28, 16)), 0xfffc0000);
    assert_eq!(texture2d_bytes(&d(16382, 16384, 61, 16)), 0xfff80000);
    assert_eq!(texture2d_bytes(&d(16383, 16384, 61, 16)), 0x1_0000_0000);
    assert_eq!(texture2d_bytes(&d(4096, 699040, 103, 1)), 0xffff0000);
    assert_eq!(texture2d_bytes(&d(4096, 349520, 104, 1)), 0xffff0000);

    kikizake::model::set_arch(64);
    assert_eq!(allocation_refused(dev, &d(16385, 16385, 28, 1)), None);
    assert_eq!(allocation_refused(dev, &d(23171, 23171, 28, 1)), None);
    assert_eq!(allocation_refused(dev, &d(32768, 32767, 28, 1)), None);
    assert_eq!(allocation_refused(dev, &d(16384, 65535, 28, 1)), None);
    assert_eq!(allocation_refused(dev, &d(16384, 65536, 28, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(32768, 32768, 28, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(65536, 32768, 61, 1)), None);
    assert_eq!(allocation_refused(dev, &d(65536, 65536, 61, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(48841, 87931, 61, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(4096, 699040, 103, 1)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 699042, 103, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(4096, 349520, 105, 1)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 349522, 105, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(32768, 262140, 71, 1)), None);
    assert_eq!(allocation_refused(dev, &d(32768, 262144, 71, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(32768, 131068, 73, 1)), None);
    assert_eq!(allocation_refused(dev, &d(32768, 131072, 73, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(4096, 16384, 28, 2)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 16384, 28, 4)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 16384, 28, 8)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 16383, 28, 16)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 16384, 28, 16)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(16382, 16384, 61, 16)), None);
    assert_eq!(allocation_refused(dev, &d(16383, 16384, 61, 16)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(16384, 16383, 61, 16)), None);
    assert_eq!(allocation_refused(dev, &d(16385, 1, 28, 4)), Some(E_INVALIDARG));
    assert_eq!(allocation_refused(dev, &d(16384, 1, 28, 4)), None);

    kikizake::model::set_arch(32);
    assert_eq!(allocation_refused(dev, &d(16385, 16385, 28, 1)), None);
    assert_eq!(allocation_refused(dev, &d(32768, 13823, 28, 1)), None);
    assert_eq!(allocation_refused(dev, &d(32768, 13824, 28, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(23171, 23171, 28, 1)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(4096, 16384, 28, 2)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 16384, 28, 4)), None);
    assert_eq!(allocation_refused(dev, &d(4096, 16384, 28, 8)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(4096, 16383, 28, 16)), Some(E_OUTOFMEMORY));
    assert_eq!(allocation_refused(dev, &d(16384, 1, 28, 4)), None);
    kikizake::model::set_arch(32);
}

/// Every 13-bit misc field on a square six-face color target with
/// render and shader bindings. Also test the cube bit outside 2D.
#[test]
fn cube_and_misc_combinations() {
    for dev in DEVICES {
        let d = Desc { fmt: if dev.d3d11() { 87 } else { 28 }, bind: 40, da: 6, ..RGBA };
        let fx = facts(dev, &d);
        let mut allowed = std::collections::BTreeSet::new();
        for sharing in [0, 2, 256, 2050, 2304] {
            for mips in [0, 1] {
                for cube in [0, 4] {
                    for clamp in [0, 128] {
                        for gdi in [0, 512] {
                            for restricted in [0, 4096] {
                                let bits = sharing + mips + cube + clamp + gdi + restricted;
                                if dev.d3d11() || bits < 8 {
                                    allowed.insert(bits);
                                }
                            }
                        }
                    }
                }
            }
        }
        for misc in 0..8192 {
            let d = Desc { misc, ..d };
            assert_eq!(
                check_with(dev, &d, false, &fx),
                if allowed.contains(&misc) { Ok(d) } else { Err(E_INVALIDARG) },
                "{dev:?} {d:?}"
            );
        }
        for dim in [1, 3] {
            for da in 1..=18 {
                for w in 1..=16 {
                    let d = Desc { dim, w, h: if dim == 1 { 1 } else { w }, da, misc: 4, ..RGBA };
                    let want = if dev.d3d11() { Err(E_INVALIDARG) } else { Ok(Desc { misc: 0, ..d }) };
                    assert_eq!(check_desc(dev, &d, false).unwrap(), want, "{dev:?} {d:?}");
                }
            }
        }
    }
}

/// The set of valid structured strides for each width is precisely
/// its four-byte divisors through 2048. Plain and raw descriptors
/// discard the stride, constants require a multiple of 16.
#[test]
fn structured_buffer_divisors() {
    let b = Desc { dim: 4, fmt: 0, ..RGBA };
    for dev in DEVICES {
        let fx = facts(dev, &b);
        for w in (0..=128).chain([2048, 2052, 4096, 8192]) {
            let strides: Vec<_> = (1..=512).map(|k| 4 * k).filter(|q| w > 0 && w % q == 0).collect();
            for q in 0..=2052 {
                for (misc, bind) in [(0, 4), (0, 8), (32, 8), (64, 8), (96, 8)] {
                    let d = Desc { w, q, misc, bind, ..b };
                    let ok = match (misc, bind) {
                        (0, 4) => w > 0 && w % 16 == 0,
                        (0, 8) => w > 0,
                        (32, 8) => w > 0 && dev.d3d11(),
                        (64, 8) => dev.d3d11() && strides.contains(&q),
                        _ => false,
                    };
                    let want = if ok { Ok(Desc { q: if misc == 64 { q } else { 0 }, ..d }) } else { Err(E_INVALIDARG) };
                    assert_eq!(check_with(dev, &d, false, &fx), want, "{dev:?} {d:?}");
                }
            }
        }
    }
}

/// Every mip/slice interval in a 4x5 array, plus zero, oversized
/// and overflowing counts. A count of -1 takes the remaining entries.
#[test]
fn shader_array_intervals_and_defaults() {
    let range = |start: u32, n: u32, limit: u32| {
        let len = if n == u32::MAX { limit.saturating_sub(start) } else { n };
        (len > 0 && u64::from(start) + u64::from(len) <= u64::from(limit)).then_some(len)
    };
    let vals: Vec<_> = (0..=6).chain([u32::MAX - 1, u32::MAX]).collect();
    for dev in DEVICES {
        for dim in [1, 2] {
            for mip in 1..=5 {
                for slices in 1..=8 {
                    let d = Desc { dim, mips: mip, da: slices, h: if dim == 1 { 1 } else { 16 }, ..RGBA };
                    let fx = view_facts(dev, &d, 28);
                    let mut want = vec![28, dim * 2 + u32::from(slices > 1), 0, mip];
                    if slices > 1 {
                        want.extend([0, slices]);
                    }
                    assert_eq!(check_view_with(dev, 0, &d, None, false, &fx), Ok(want));
                }
            }
            let d = Desc { dim, da: 5, mips: 4, h: if dim == 1 { 1 } else { 16 }, ..RGBA };
            let fx = view_facts(dev, &d, 28);
            for &a in &vals {
                for &b in &vals {
                    for &c in &vals {
                        for &e in &vals {
                            let req = [0, dim * 2 + 1, a, b, c, e];
                            let want = match (range(a, b, 4), range(c, e, 5)) {
                                (Some(m), Some(n)) => Ok(vec![28, dim * 2 + 1, a, m, c, n]),
                                _ => Err(E_INVALIDARG),
                            };
                            assert_eq!(check_view_with(dev, 0, &d, Some(&req), false, &fx), want);
                        }
                    }
                }
            }
        }
    }
}

/// For a plain R32_FLOAT buffer view, enumerate all start/count
/// combinations through one element past the end and all low flag
/// nibbles. BUFFEREX ignores every flag except RAW on a plain buffer.
#[test]
fn buffer_view_intervals() {
    for dev in DEVICES {
        let buf = Desc { dim: 4, fmt: 0, ..RGBA };
        let fx = view_facts(dev, &buf, 41);
        for w in 1..=48 {
            let d = Desc { w, ..buf };
            for start in (0..=13).chain([u32::MAX]) {
                for n in (0..=13).chain([u32::MAX]) {
                    let fits = n > 0 && 4 * (u64::from(start) + u64::from(n)) <= u64::from(w);
                    for flags in 0..16 {
                        let req = [41, 11, start, n, flags];
                        let want = if fits && flags % 2 == 0 { Ok(req.to_vec()) } else { Err(E_INVALIDARG) };
                        assert_eq!(check_view_with(dev, 0, &d, Some(&req), false, &fx), want, "{dev:?} {w} {req:?}");
                    }
                    let req = [41, 1, start, n];
                    assert_eq!(
                        check_view_with(dev, 0, &d, Some(&req), false, &fx),
                        if fits { Ok(req.to_vec()) } else { Err(E_INVALIDARG) }
                    );
                }
            }
        }
    }
}

/// For a single-sampled depth array only one multisample dimension
/// per API fails on creation after a successful description check.
#[test]
fn depth_view_check_and_creation() {
    for dev in DEVICES {
        for da in 1..=16 {
            let d = Desc { da, fmt: 45, bind: 64, ..RGBA };
            let fx = view_facts(dev, &d, 45);
            for ms in [5, 6] {
                for flag in 0..if dev.d3d11() { 8 } else { 1 } {
                    let mut req = vec![45, ms];
                    if dev.d3d11() {
                        req.push(flag);
                    }
                    if ms == 6 {
                        req.extend([0, da]);
                    }
                    for check in [true, false] {
                        let refused = da > 1 && ms == if dev.d3d11() { 5 } else { 6 };
                        let want = if flag > 3 {
                            Err(E_INVALIDARG)
                        } else if !check && refused {
                            Err(0x8007000e)
                        } else {
                            Ok(req.clone())
                        };
                        assert_eq!(check_view_with(dev, 2, &d, Some(&req), check, &fx), want, "{dev:?} {req:?} {da}");
                    }
                }
            }
        }
    }
}

/// Every even width through 32 and height 1..16, both checks and
/// creation, typed, inferred and default descriptions.
#[test]
fn packed_video_has_no_same_format_shader_view() {
    let dev = Dev::D11(0xb000);
    for fmt in 107..=109 {
        for n in 1..=16 {
            for h in 1..=16 {
                let d = Desc { fmt, w: 2 * n, h, ..RGBA };
                let fx = view_facts(dev, &d, fmt);
                for check in [false, true] {
                    for req in [None, Some([fmt, 4, 0, 1]), Some([0, 4, 0, 1])] {
                        kikizake::spec::take();
                        assert_eq!(
                            check_view_with(dev, 0, &d, req.as_ref().map(|a| a.as_slice()), check, &fx),
                            Err(E_INVALIDARG)
                        );
                        assert!(kikizake::spec::take().contains("D3DRES.VIEW.YUY2"));
                    }
                }
            }
        }
    }
}
