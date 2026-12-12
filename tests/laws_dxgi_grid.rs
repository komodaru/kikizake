//! DXGI argument laws. Use the finite sets of legal combinations and
//! integer cell membership as references for the model's bit checks
//! and rectangle arithmetic.
use kikizake::model::{
    ModelContext,
    d3d12::{
        DXGI_ERROR_INVALID_CALL, E_OUTOFMEMORY, Present1, S_OK, assoc_hr, chain_desc, hdr_taken, present1_refused,
    },
};
use std::collections::BTreeSet;

const CHAIN: [u32; 12] = [3, 3, 28, 0, 1, 0, 0x20, 2, 0, 3, 0, 0];

#[test]
fn association_and_metadata_domains() {
    for flags in (0..=65535).chain((16..32).map(|bit| 1 << bit)) {
        assert_eq!(assoc_hr(flags), if flags < 8 { S_OK } else { DXGI_ERROR_INVALID_CALL });
    }
    let legal = [(0, 0, true), (1, 28, false), (2, 72, false)];
    for kind in (0..=255).chain([u32::MAX]) {
        for size in (0..=255).chain([u32::MAX]) {
            for null in [false, true] {
                assert_eq!(hdr_taken(kind, size, null), legal.contains(&(kind, size, null)));
            }
        }
    }
}

fn subsets(flags: &[u32]) -> BTreeSet<u32> {
    let mut set = BTreeSet::from([0]);
    for flag in flags {
        let more: Vec<_> = set.iter().map(|a| a + flag).collect();
        set.extend(more);
    }
    set
}

/// Every combination of allowed usage and chain flags, crossed with
/// both stereo values, both effects, all valid alpha/scaling choices and
/// all four formats. Sweep every 16-bit field value individually plus
/// the remaining single bits. Successful calls preserve every field.
#[test]
fn flip_chain_cartesian_product() {
    let flags = subsets(&[2, 32, 64, 2048, 4096, 8192]);
    let usage = subsets(&[16, 32, 64]);
    let formats = BTreeSet::from([10, 24, 28, 87]);
    let scales = BTreeSet::from([0, 1]);
    let alphas = BTreeSet::from([0, 3]);
    for (index, allowed) in [(2, &formats), (6, &usage), (8, &scales), (10, &alphas), (11, &flags)] {
        for v in (0..=65535).chain((16..32).map(|bit| 1 << bit)) {
            let mut d = CHAIN;
            d[index] = v;
            let want = if allowed.contains(&v) { Ok(d) } else { Err(DXGI_ERROR_INVALID_CALL) };
            assert_eq!(chain_desc(&d), want, "field {index} value {v:x}");
        }
    }
    for &f in &formats {
        for &u in &usage {
            for &fl in &flags {
                for &a in &alphas {
                    for &s in &scales {
                        for stereo in [0, 1] {
                            for effect in [3, 4] {
                                let d = [64, 64, f, stereo, 1, 0, u, 2, s, effect, a, fl];
                                assert_eq!(chain_desc(&d), Ok(d));
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Avoid the variable x86 allocation range. Include dimensions whose
/// product with the buffer count exceeds u64 and either zero dimension.
#[test]
fn address_space_limits() {
    for arch in [32, 64] {
        ModelContext::recorded(arch, "").evaluate(|| {
            for count in 2..=16 {
                for w in [0, 1, 64, 1024, 8192, 16384, 1 << 29, 1 << 31, u32::MAX] {
                    for h in [0, 1, 64, 1024, 10000, 15000, 16384, 1 << 29, 1 << 31, u32::MAX] {
                        let mut d = CHAIN;
                        (d[0], d[1], d[7]) = (w, h, count);
                        let mut expected = d;
                        if w == 0 || h == 0 {
                            (expected[0], expected[1]) = (64, 64);
                        }
                        let pixels = u64::from(expected[0]) * u64::from(expected[1]);
                        if arch == 64 || pixels <= 327_680_000 / count as u64 {
                            assert_eq!(chain_desc(&d), Ok(expected));
                        } else if pixels >= 491_520_000 / count as u64 {
                            assert_eq!(chain_desc(&d), Err(E_OUTOFMEMORY));
                        }
                    }
                }
            }
        });
    }
}

/// A rectangle is valid if it contributes at least one unit cell and
/// every cell stays in the 3x3 bitmap before and after translation.
fn visible([l, t, r, b]: [i32; 4], dx: i32, dy: i32) -> bool {
    let mut any = false;
    for x in l..r {
        for y in t..b {
            any = true;
            for (p, shift) in [(x, dx), (y, dy)] {
                if !(0..3).contains(&p) || !(0..3).contains(&(i64::from(p) - i64::from(shift))) {
                    return false;
                }
            }
        }
    }
    any
}

/// All four rectangle endpoints on a one-cell padded 3x3 bitmap, with
/// all offsets in [-3,3]^2 and the two extremes of each signed offset.
/// Include dirty-only, scroll-only and combined presentations.
#[test]
fn dirty_and_scroll_cells() {
    let offsets: Vec<_> = (-3..=3).chain([i32::MIN, i32::MAX]).collect();
    for code in 0..6_i32.pow(4) {
        let rect = [1, 6, 36, 216].map(|k| code / k % 6 - 1);
        let inside = visible(rect, 0, 0);
        for &dx in &offsets {
            for &dy in &offsets {
                let scroll = Some((rect, dx, dy));
                let good = inside && visible(rect, dx, dy);
                for dirty in [&[][..], &[[1, 1, 2, 2]][..]] {
                    let p = Present1 { sync: 0, flags: 0, scroll, dirty };
                    assert_eq!(present1_refused(&p, &CHAIN, false), !good, "{rect:?} {dx} {dy}");
                    assert!(present1_refused(&p, &CHAIN, true));
                }
            }
        }
        for effect in [3, 4] {
            let mut d = CHAIN;
            d[9] = effect;
            for fresh in [true, false] {
                for flags in [0, 1, 2, 4, 0x100] {
                    let p = Present1 { sync: 0, flags, scroll: None, dirty: &[rect] };
                    let ok =
                        effect == 3 && inside && (!fresh || rect == [0, 0, 3, 3]) && matches!(flags, 0 | 4 | 0x100);
                    assert_eq!(present1_refused(&p, &d, fresh), !ok);
                    let p = Present1 { dirty: &[[0, 0, 3, 3], rect], ..p };
                    assert_eq!(present1_refused(&p, &d, fresh), fresh || !ok);
                    let p = Present1 { scroll: Some((rect, 0, 0)), dirty: &[], ..p };
                    assert_eq!(present1_refused(&p, &d, fresh), fresh || !ok);
                }
            }
        }
    }
    let mut d = CHAIN;
    d[0] = u32::MAX;
    let p = Present1 { sync: 0, flags: 0, scroll: Some(([0, 0, 1, 1], i32::MIN, 0)), dirty: &[] };
    assert!(!present1_refused(&p, &d, false));
}
