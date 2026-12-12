//! D3D12 copyable footprints. Construct logical mip and plane lists
//! first, then pack a requested slice independently of resource indices.
use kikizake::{
    model::d3d12::{Fp, alloc, footprints},
    resource_desc::Desc,
};

const BAD: Fp = (u64::MAX, !0, !0, !0, !0, u64::MAX, !0, u64::MAX);
fn invalid(n: u32) -> (Vec<Fp>, u64) {
    (vec![BAD; n as usize], u64::MAX)
}

#[test]
fn buffer_width_edges_and_ranges() {
    for w in (0..=4096).chain(u32::MAX - 4096..=u32::MAX) {
        for first in [0, 1, 2, u32::MAX] {
            for n in 0..=3 {
                let expected = if w == 0 || w == u32::MAX || first > 1 || n > 1 - first {
                    invalid(n)
                } else if n == 0 {
                    (vec![], 0)
                } else {
                    let row = u64::from(w);
                    // The model widens RowPitch internally. The executor emits its low DWORD.
                    (vec![(513, 0, w, 1, 1, (row + 255) & !255, 1, row)], row)
                };
                assert_eq!(footprints(first, n, 513, &Desc::buffer(w)).unwrap(), expected);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Plane {
    fmt: u32,
    w: u32,
    h: u32,
    depth: u32,
    rows: u32,
    bytes: u64,
}

fn levels(d: &Desc) -> Vec<Plane> {
    let block = match d.fmt {
        68 | 69 | 107..=109 => (2, 1),
        70..=84 | 94..=99 => (4, 4),
        _ => (1, 1),
    };
    let slices = if d.dim == 4 { 1 } else { d.d };
    let mut out = Vec::new();
    for plane in 0..if matches!(d.fmt,19..=22|44..=47|103..=105) { 2 } else { 1 } {
        let (fmt, bytes) = match (d.fmt, plane) {
            (19..=22 | 44..=47, 0) => (39, 4),
            (19..=22 | 44..=47, 1) => (60, 1),
            (103, 0) => (60, 1),
            (103, 1) => (48, 2),
            (104 | 105, 0) => (53, 2),
            (104 | 105, 1) => (33, 4),
            (f @ (70..=72 | 79..=81 | 108 | 109), _) => (f, 8),
            (f @ (73..=78 | 82..=84 | 94..=99), _) => (f, 16),
            (113, _) => (113, 1),
            (114, _) => (114, 2),
            (f @ (28 | 68 | 69 | 89 | 101 | 107), _) => (f, 4),
            (other, plane) => panic!("unknown format {other}, plane {plane}"),
        };
        let subsampled = plane == 1 && matches!(d.fmt, 103..=105);
        for _ in 0..slices {
            let (mut w, mut h, mut depth) = (d.w, d.h, if d.dim == 4 { d.d } else { 1 });
            if subsampled {
                w /= 2;
                h /= 2;
            }
            for m in 1.. {
                let cols = w.div_ceil(block.0);
                let rows = h.div_ceil(block.1);
                out.push(Plane {
                    fmt,
                    w: cols * block.0,
                    h: rows * block.1,
                    depth,
                    rows,
                    bytes: u64::from(cols) * bytes,
                });
                if m == d.mips || d.mips == 0 && (w, h, depth) == (1, 1, 1) {
                    break;
                }
                (w, h, depth) = ((w / 2).max(1), (h / 2).max(1), (depth / 2).max(1));
            }
        }
    }
    out
}

fn pack(planes: &[Plane], base: u64, align: u64) -> (Vec<Fp>, u64) {
    let (mut pos, mut end) = (0_u64, 0_u64);
    let mut out = Vec::new();
    for &Plane { fmt, w, h, depth, rows, bytes } in planes {
        pos = (pos + 511) & !511;
        let pitch = (bytes + align - 1) & !(align - 1);
        let padded = pitch * u64::from(rows) * u64::from(depth);
        out.push((base + pos, fmt, w, h, depth, pitch, rows, bytes));
        end = pos + u64::from((padded - pitch + bytes) as u32);
        pos += u64::from(padded as u32);
    }
    (out, end)
}

/// Every packed pair, mip-restricted video, planar depth/stencil, 4:2:0
/// and BC format, plus RGBA8. All dimensions 1..9 and row-pitch edges,
/// all mip counts 0..2 and every slice of a two-element array.
#[test]
fn logical_planes_and_packed_rows() {
    for f in (19..=22)
        .chain(44..=47)
        .chain(68..=84)
        .chain(94..=99)
        .chain([28, 89, 101, 103, 104, 105, 107, 108, 109, 113, 114])
    {
        let video = matches!(f, 103..=105);
        let align = if video || matches!(f,19..=22|44..=47) { 512 } else { 256 };
        for w in (1..=9).chain([63, 64, 65, 127, 128, 129, 255, 256, 257, 510, 512, 514]) {
            for h in 1..=9 {
                for m in 0..=2 {
                    let d = Desc::tex(3, w, h, 2, m, f);
                    let invalid_size = matches!(f,68|69|103..=105|107..=109) && w % 2 != 0 || video && h % 2 != 0;
                    let single = matches!(f,89|101|103..=105|107..=109|113|114);
                    if invalid_size || single && m != 1 {
                        assert_eq!(footprints(0, 2, 17, &d).unwrap(), invalid(2), "{d:?}");
                        continue;
                    }
                    let parts = levels(&d);
                    for first in 0..=parts.len() {
                        for n in 0..=(parts.len() - first + 1).min(16) {
                            let want = match parts.get(first..first + n) {
                                Some(slice) => pack(slice, 17, align),
                                None => invalid(n as u32),
                            };
                            let got = footprints(first as u32, n as u32, 17, &d).unwrap();
                            assert_eq!(got, want, "{d:?} first={first} n={n}");
                        }
                    }
                }
            }
        }
    }
}

/// Straddle the 4 GiB limit both as the reach of one subresource
/// and in the sum across slices, with bases above and below a DWORD.
#[test]
fn modular_reach_and_unwrapped_offsets() {
    for w in 16320..=16384 {
        for h in 16320..=16384 {
            for base in [0, 0xffff_fff1] {
                let d = Desc::tex(3, w, h, 5, 1, 28);
                assert_eq!(footprints(0, 5, base, &d).unwrap(), pack(&levels(&d), base, 256));
            }
        }
    }
    for w in 16320..=16448 {
        for h in 65472..=65600 {
            let d = Desc::tex(3, w, h, 1, 1, 28);
            assert_eq!(footprints(0, 1, 0, &d).unwrap(), pack(&levels(&d), 0, 256));
        }
    }
    for size in 1008..=1040 {
        let d = Desc::tex(4, size, size, size, 4, 28);
        assert_eq!(footprints(0, 4, 13, &d).unwrap(), pack(&levels(&d), 13, 256));
    }
}

/// Explicit mip levels may continue after the texture has reached
/// 1x1x1. Test every ABI index, especially 32 and all of its multiples.
#[test]
fn all_mip_indices_stay_at_one() {
    for dim in 2..=4 {
        let d = Desc::tex(dim, 257, if dim == 2 { 1 } else { 131 }, if dim == 4 { 91 } else { 1 }, 65535, 28);
        let all = levels(&d);
        for (first, chunk) in all.chunks(16).enumerate() {
            assert_eq!(footprints(16 * first as u32, chunk.len() as u32, 0, &d).unwrap(), pack(chunk, 0, 256));
        }
    }
}

/// A 64 KiB tile has 2^(16-log2(bytes)) elements. Distribute these
/// address bits as evenly as possible from x to y to z. Check both
/// layout variants, both sides of each tile boundary and every mip
/// count up to 12, plus several complete turns of a 32-bit shift.
#[test]
fn standard_tiles_by_address_bits() {
    for axes in [2, 3] {
        for (fmt, log_bytes) in [(61, 0), (56, 1), (28, 2), (10, 3), (2, 4)] {
            let bits = 16 - log_bytes;
            let [tw, th, td] = [0, 1, 2].map(|i| if i < axes { 1_u32 << ((bits + axes - 1 - i) / axes) } else { 1 });
            for layout in [2, 3] {
                for w in tw - 2..=tw + 2 {
                    for h in th - 2..=th + 2 {
                        let depths = if axes == 3 { td - 2..=td + 2 } else { 1..=if layout == 2 { 1 } else { 3 } };
                        for depth in depths {
                            for mips in (0..=12).chain([33, 65]) {
                                let mut d = Desc::tex(axes + 1, w, h, depth, mips, fmt);
                                d.layout = layout;
                                let mut tiles = 0_u64;
                                let (mut x, mut y, mut z) = (w, h, if axes == 3 { depth } else { 1 });
                                for i in 1.. {
                                    tiles += u64::from(x.div_ceil(tw) * y.div_ceil(th) * z.div_ceil(td));
                                    if i == mips || mips == 0 && (x, y, z) == (1, 1, 1) {
                                        break;
                                    }
                                    (x, y, z) = ((x / 2).max(1), (y / 2).max(1), (z / 2).max(1));
                                }
                                if axes == 2 {
                                    tiles *= u64::from(depth);
                                }
                                assert_eq!(alloc(&d).unwrap(), (tiles * 65536, 65536), "{d:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
