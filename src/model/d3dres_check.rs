//! Which resource and view descriptions Direct3D 10 and 11 accept, and what GetDesc gives back;
//! the format support each device reports.

use crate::spec::clause;
use super::d3dres::{Dev, Resource};
use super::Res;

pub const E_INVALIDARG: u32 = 0x8007_0057;
pub const E_OUTOFMEMORY: u32 = 0x8007_000e;
pub const E_FAIL: u32 = 0x8000_4005;
pub const S_FALSE: u32 = 1;

/// a resource description: dim 1..3 textures, 4 a buffer (w: bytes, q: the stride)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Desc {
    pub dim: u32,
    pub w: u32,
    pub h: u32,
    pub da: u32,
    pub mips: u32,
    pub fmt: u32,
    pub usage: u32,
    pub bind: u32,
    pub cpu: u32,
    pub misc: u32,
    pub count: u32,
    pub q: u32,
}

use super::d3dfmt_table::{Row, TABLES};
use crate::spec::hit;

fn level_name(l: u32) -> String {
    format!("{}_{}", l >> 12, l >> 8 & 0xf)
}

/// the measured answers of a device for a format
pub fn support(dev: Dev, f: u32) -> Row {
    let key = match dev {
        Dev::D11(l) => format!("d3d11res:fmt-{}", level_name(l)),
        Dev::D10 => "d3d10res:fmt-10".into(),
        Dev::D101(l) => format!("d3d10res:fmt-{}", level_name(l)),
    };
    let t = TABLES.iter().find(|t| t.0 == key).map_or(&[][..], |t| t.1);
    hit(clause::D3DRES_FMT);
    *t.iter().find(|r| r.0 == f).unwrap_or(&(f, E_FAIL, 0, E_FAIL, 0, [0; 4]))
}

/// the line `fmt` prints
pub fn fmt_line(dev: Dev, f: u32) -> Res<String> {
    let r = support(dev, f);
    let mut s = if dev.d3d11() { format!("fmt {f} {:08x} {:x} {:08x} {:x} ms", r.1, r.2, r.3, r.4) } else { format!("fmt {f} {:08x} {:x} - - ms", r.1, r.2) };
    for q in r.5 {
        if q == E_INVALIDARG {
            s += &format!(" x{q:x}");
        } else {
            s += &format!(" {q}");
        }
    }
    Ok(s)
}

pub const BIND_VB: u32 = 1;
pub const BIND_IB: u32 = 2;
pub const BIND_CB: u32 = 4;
pub const BIND_SRV: u32 = 8;
pub const BIND_SO: u32 = 0x10;
pub const BIND_RTV: u32 = 0x20;
pub const BIND_DSV: u32 = 0x40;
pub const BIND_UAV: u32 = 0x80;

/// the support bits of a format and of every format of its typeless group (a typeless resource
/// can be bound through any of them)
pub fn group_support(dev: Dev, f: u32) -> u32 {
    let g = super::d3dres::group(f);
    let mut s = support(dev, f).2;
    if super::dxgifmt::format(f).is_some_and(|x| x.num == super::dxgifmt::Num::Typeless) {
        for m in 1..=132 {
            if super::d3dres::group(m) == g {
                s |= support(dev, m).2;
            }
        }
    }
    s
}

/// the support bits UAV binding goes by (MEASURED, tex-format-*): a typeless format's group's,
/// an sRGB format's UNORM sibling's, R10G10B10_XR_BIAS_A2's the R10G10B10A2 group's, and
/// B8G8R8X8_TYPELESS takes B8G8R8A8_UNORM's; on 2D textures only (tex-random-154)
pub fn uav_support(dev: Dev, f: u32, dim: u32) -> u32 {
    match f {
        89 => group_support(dev, 23),
        92 => group_support(dev, 92) | support(dev, 87).2,
        _ if dim != 2 => group_support(dev, f),
        29 | 72 | 75 | 78 | 99 => support(dev, f - 1).2,
        91 => support(dev, 87).2,
        93 => support(dev, 88).2,
        _ => group_support(dev, f),
    }
}

/// the largest size of each dimension: (1D/2D, 3D, array, cube)
fn limits(dev: Dev) -> (u32, u32, u32, u32) {
    match dev.level() {
        l if l >= 0xb000 => (16384, 2048, 2048, 16384),
        l if l >= 0xa000 => (8192, 2048, 512, 8192),
        0x9300 => (4096, 256, 1, 4096),
        _ => (2048, 256, 1, 512),
    }
}

/// the mip levels of a full chain
pub fn full_chain(d: &Desc) -> u32 {
    let m = match d.dim {
        1 => d.w,
        2 => d.w.max(d.h),
        _ => d.w.max(d.h).max(d.da),
    };
    m.max(1).bit_width()
}

/// a 2D texture past the level's sizes, which a check passes (DESC.BIG)
pub fn past_level_size(dev: Dev, d: &Desc) -> bool {
    let (l2, _, _, _) = limits(dev);
    d.dim == 2 && (d.w > l2 || d.h > l2)
}

/// what check_desc takes from the format tables for a description's format: whether the format
/// is known, its typeless group's support bits, the bits binding goes by, the UAV support bits,
/// its element's width and height in pixels, the quality levels of 2, 4, 8 and 16 samples
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub known: bool,
    pub s: u32,
    pub bs: u32,
    pub uav: u32,
    pub bw: u32,
    pub bh: u32,
    pub q: [u32; 4],
}

/// the format tables' facts for a description
pub fn facts(dev: Dev, d: &Desc) -> Facts {
    let f = super::dxgifmt::format(d.fmt);
    let s = group_support(dev, d.fmt);
    Facts {
        known: f.is_some(),
        s,
        bs: if d.fmt == 89 { group_support(dev, 23) } else { s },
        uav: uav_support(dev, d.fmt, d.dim),
        bw: f.map_or(1, |f| f.bw),
        bh: f.map_or(1, |f| f.bh),
        q: support(dev, d.fmt).5,
    }
}

/// Ok(the description GetDesc gives) or Err(the HRESULT)
pub fn check_desc(dev: Dev, d: &Desc, init: bool) -> Res<Result<Desc, u32>> {
    Ok(check_with(dev, d, init, &facts(dev, d)))
}

/// D3DRES.DESC: check_desc of a description whose format has these facts (the rule
/// spec/lean/Kikizake/D3d11/Desc.lean proves its clauses of)
pub fn check_with(dev: Dev, d: &Desc, init: bool, fx: &Facts) -> Result<Desc, u32> {
    hit(clause::D3DRES_DESC);
    let bad = Err(E_INVALIDARG);
    let mut g = *d;
    // usage and CPU access
    // (MEASURED: default resources may have CPU access; other CPU bits refused)
    if d.cpu & !0x30000 != 0 {
        return bad;
    }
    match d.usage {
        // (MEASURED: not a depth stencil target)
        0 => {
            if d.cpu != 0 && d.bind & BIND_DSV != 0 {
                return bad;
            }
        }
        1 => {
            // (MEASURED: an immutable resource is bound somewhere, never as a target)
            if !init || d.cpu != 0 || d.bind == 0 || d.bind & (BIND_RTV | BIND_DSV | BIND_UAV | BIND_SO) != 0 {
                return bad;
            }
        }
        2 => {
            // (MEASURED: a dynamic resource is bound somewhere, never as a target)
            if d.cpu != 0x10000 || d.bind == 0 || d.bind & (BIND_RTV | BIND_DSV | BIND_UAV | BIND_SO) != 0 {
                return bad;
            }
        }
        3 => {
            if d.bind != 0 || d.cpu == 0 {
                return bad;
            }
        }
        // (MEASURED: usage 0xffffffff passes as staging does)
        0xffff_ffff if d.bind == 0 && d.cpu != 0 => {
            hit(clause::D3DRES_DESC_USAGEFF);
        }
        _ => return bad,
    }
    if d.dim == 4 {
        return check_buf(dev, d);
    }
    if !fx.known {
        return bad;
    }
    let s = fx.s;
    let (l2, l3, la, _lc) = limits(dev);
    let dimbit = [0, 0x10, 0x20, 0x40].get(usize::try_from(d.dim).unwrap_or(usize::MAX)).copied().unwrap_or(0);
    if s & dimbit == 0 {
        return bad;
    }
    let (w, h, da) = (d.w, if d.dim == 1 { 1 } else { d.h }, d.da);
    if w == 0 || h == 0 || da == 0 {
        return bad;
    }
    let lim = if d.dim == 3 { l3 } else { l2 };
    if d.dim != 3 && da > la.max(1) {
        return bad;
    }
    if w >= 0x8000_0000 || h >= 0x8000_0000 || d.dim == 3 && da >= 0x8000_0000 {
        hit(clause::D3DRES_DESC_SIZE);
        return bad;
    }
    // (MEASURED, big-*: 1D and 3D textures stop at the level's sizes; a 2D one of one level
    // and one slice is checked against 2^23 texels a side instead (8388608 wide passes,
    // 8650752 does not, whatever the texel's bytes; 32768 by 32768 passes); with more levels or
    // slices the level's sizes hold, big-bytes)
    if d.dim != 2 && (w > lim || h > lim || d.dim == 3 && da > l3) {
        hit(clause::D3DRES_DESC_BIG);
        return bad;
    }
    if d.dim == 2 && (w > lim || h > lim) {
        hit(clause::D3DRES_DESC_BIG);
        if da != 1 || d.mips != 1 || w > 1 << 23 || h > 1 << 23 {
            return bad;
        }
    }
    // (MEASURED: the top level of a block format is whole blocks, tex-random-169)
    if w % fx.bw.max(1) != 0 || h % fx.bh.max(1) != 0 {
        hit(clause::D3DRES_DESC_BLOCKSIZE);
        return bad;
    }
    let full = full_chain(&Desc { h, ..*d });
    if d.mips > full {
        return bad;
    }
    if d.mips == 0 {
        g.mips = full;
    }
    // (MEASURED: more than one mip needs the MIP bit, a cube the TEXTURECUBE bit and CPU
    // access the CPU_LOCKABLE bit; tex-format-89, 101, 106)
    // (MEASURED: Direct3D 10 drops TEXTURECUBE from a 1D or 3D description, d3d10res
    // tex-random-16)
    if !dev.d3d11() && d.dim != 2 && d.misc & 4 != 0 {
        hit(clause::D3DRES_DESC_CUBE10);
        g.misc &= !4;
    }
    let cube = g.misc & 4 != 0;
    if g.mips > 1 && s & 0x1000 == 0 || cube && s & 0x80 == 0 || d.cpu != 0 && s & 0x20000 == 0 {
        return bad;
    }
    let bs = fx.bs;
    // binding
    if d.bind & !(BIND_SRV | BIND_RTV | BIND_DSV | BIND_UAV) != 0 {
        return bad;
    }
    for (b, need) in [(BIND_SRV, 0x100), (BIND_RTV, 0x4000), (BIND_DSV, 0x10000), (BIND_UAV, 0x2000000)] {
        if d.bind & b != 0 && (if b == BIND_UAV { fx.uav } else { bs }) & need == 0 {
            return bad;
        }
    }
    // (MEASURED: no 3D depth stencil, tex-random-7)
    if d.bind & BIND_DSV != 0 && (d.bind & (BIND_RTV | BIND_UAV) != 0 || d.dim == 3) {
        return bad;
    }
    // flags (MEASURED: GENERATE_MIPS 1, SHARED 2, TEXTURECUBE 4, RESOURCE_CLAMP 0x80,
    // SHARED_KEYEDMUTEX 0x100, GDI_COMPATIBLE 0x200, RESTRICTED_CONTENT 0x1000 on textures)
    hit(clause::D3DRES_DESC_MISC);
    // (MEASURED: Direct3D 10 has GENERATE_MIPS, SHARED and TEXTURECUBE only, d3d10res
    // tex2-*-misc-*)
    let known = if dev.d3d11() { 1 | 2 | 4 | 0x80 | 0x100 | 0x200 | 0x800 | 0x1000 } else { 1 | 2 | 4 };
    if d.misc & !known != 0 {
        return bad;
    }
    // (MEASURED: sharetex-*; D3D11_RESOURCE_MISC_FLAG: SHARED and SHARED_KEYEDMUTEX exclude each
    // other, SHARED_NTHANDLE goes with one of them on a single-sampled color texture of default
    // usage)
    if d.misc & (2 | 0x100) == 2 | 0x100 {
        hit(clause::D3DRES_DESC_SHARED);
        return bad;
    }
    if d.misc & 0x800 != 0 && (d.misc & (2 | 0x100) == 0 || d.usage != 0 || d.count > 1 || d.bind & BIND_DSV != 0) {
        hit(clause::D3DRES_DESC_SHARED);
        return bad;
    }
    // (MEASURED: gditex-*; GDI_COMPATIBLE: a render target of one level and one sample, not
    // staging)
    if d.misc & 0x200 != 0 && (d.bind & BIND_RTV == 0 || g.mips != 1 || d.count > 1 || d.usage == 3) {
        hit(clause::D3DRES_DESC_SHARED);
        return bad;
    }
    // (MEASURED: RESTRICTED_CONTENT only on 2D textures)
    if d.misc & 0x1000 != 0 && d.dim != 2 {
        return bad;
    }
    // (MEASURED: a 3D default texture with CPU access has one mip)
    if d.dim == 3 && d.usage == 0 && d.cpu != 0 && g.mips != 1 {
        return bad;
    }
    // (MEASURED: Direct3D 10.0 has no arrays of cubes, d3d10res view-cubea-*)
    if cube && (d.dim != 2 || da % 6 != 0 || w != h || dev == Dev::D10 && da != 6) {
        return bad;
    }
    if d.misc & 1 != 0 && d.bind & (BIND_SRV | BIND_RTV) != BIND_SRV | BIND_RTV {
        return bad;
    }
    if d.misc & 0x200 != 0 && !matches!(d.fmt, 87 | 90 | 91) {
        return bad;
    }
    if (d.usage == 3 || d.usage == 0xffff_ffff) && d.misc & (1 | 0x80 | 0x1000) != 0 {
        return bad;
    }
    // (MEASURED: not immutable restricted content, tex-random-30)
    if d.usage == 1 && d.misc & 0x1000 != 0 {
        return bad;
    }
    // (MEASURED: a multisampled default texture has no CPU access, tex-random-207)
    if d.usage == 0 && d.cpu != 0 && d.count > 1 {
        return bad;
    }
    // (dynamic: one mip, one array slice, nothing shared)
    // (MEASURED: Direct3D 10 wants the 1 written, not 0 for a one-mip chain, d3d10res
    // tex-random-218)
    if d.usage == 2 && (g.mips != 1 || !dev.d3d11() && d.mips != 1 || d.dim != 3 && da != 1 || d.misc & !4 != 0) {
        return bad;
    }
    // multisampling
    if d.dim == 2 {
        if d.count == 0 {
            return bad;
        }
        if d.count > 1 {
            let q = match d.count {
                2 => fx.q[0],
                4 => fx.q[1],
                8 => fx.q[2],
                16 => fx.q[3],
                _ => 0,
            };
            // (MEASURED: Direct3D 10.0 has no standard patterns and multisampled depth is not
            // read by shaders, d3d10res tex-random-123, tex2-f44-count-u0)
            let d10 = dev == Dev::D10 && (d.q >= 0xffff_fffe || d.bind & (BIND_SRV | BIND_DSV) == BIND_SRV | BIND_DSV);
            if d10 || q == 0 || q == E_INVALIDARG || d.q >= q && d.q < 0xffff_fffe || g.mips != 1 || d.usage != 0 || init {
                // (MEASURED: no initial data for a multisampled texture, tex-random-190)
                return bad;
            }
        } else if d.q != 0 && d.q < 0xffff_fffe && dev.d3d11() {
            // (MEASURED: Direct3D 10 takes any quality of one sample, tex2-*-quality-u0)
            // (MEASURED: one sample takes the standard and center patterns' quality)
            return bad;
        }
    }
    Ok(g)
}

/// a buffer's description (MEASURED, buf-*: one word swept at a time over a vertex, constant,
/// dynamic constant, shader resource, staging, raw and structured buffer)
pub fn check_buf(dev: Dev, d: &Desc) -> Result<Desc, u32> {
    hit(clause::D3DRES_DESC_BUF);
    let bad = Err(E_INVALIDARG);
    let mut g = *d;
    let d11 = dev.d3d11();
    // (Direct3D 10 knows no UAV binding, and passes 0x400 as 11 does the video encoder's)
    let binds = if d11 { 1 | 2 | 4 | 8 | 0x10 | 0x20 | 0x80 | 0x400 } else { 1 | 2 | 4 | 8 | 0x10 | 0x20 | 0x400 };
    let (raw, st) = (d.misc & 0x20 != 0 && d11, d.misc & 0x40 != 0 && d11);
    let miscs = if d11 { 2 | 0x10 | 0x20 | 0x40 | 0x100 } else { 2 | 4 };
    if d.w == 0 || d.bind & !binds != 0 || d.misc & !miscs != 0 {
        return bad;
    }
    // (a constant buffer: 16-byte multiples, bound as nothing else, no indirect arguments)
    if d.bind & BIND_CB != 0 && (d.w % 16 != 0 || d.bind != BIND_CB || d.misc & 0x10 != 0) {
        return bad;
    }
    // (CPU access: default buffers only for shader resources and 11, as for textures)
    if d.usage == 0 && d.cpu != 0 && (!d11 || d.bind & (BIND_VB | BIND_IB | BIND_CB | BIND_SO) != 0 || d.bind & (BIND_SRV | BIND_UAV) == 0) {
        return bad;
    }
    // (Direct3D 10 passes TEXTURECUBE everywhere and drops it)
    let cube = if d11 { 0 } else { 4 };
    if d.usage == 2 && (d.bind & (BIND_SO | BIND_RTV | BIND_UAV) != 0 || d.misc & !(0x20 | 0x40 | cube) != 0) {
        return bad;
    }
    if d.usage == 1 && d.bind & BIND_UAV != 0 {
        return bad;
    }
    if d.usage == 3 && d.misc & !(2 | 0x100 | cube) != 0 {
        return bad;
    }
    // (MEASURED: sharebuf-102: SHARED and SHARED_KEYEDMUTEX exclude each other)
    if d.misc & (2 | 0x100) == 2 | 0x100 {
        hit(clause::D3DRES_DESC_SHARED);
        return bad;
    }
    // (raw: bound as a shader resource or UAV, maybe a vertex, index buffer or target, not streamed out or a constant buffer;
    // structured: only as those, the stride a multiple of 4 that divides the size; not both)
    if raw && (st || d.bind & (BIND_SRV | BIND_UAV) == 0 || d.bind & !(BIND_VB | BIND_IB | BIND_SRV | BIND_RTV | BIND_UAV) != 0) {
        return bad;
    }
    if st && (d.bind & !(BIND_SRV | BIND_UAV | 0x400) != 0 || d.q == 0 || d.q % 4 != 0 || d.q > 2048 || d.w % d.q != 0) {
        return bad;
    }
    if !st {
        g.q = 0;
    }
    g.misc &= if d11 { !0 } else { !4 };
    Ok(g)
}

fn aligned(x: u64, a: u64) -> u64 {
    x.saturating_add(a - 1) / a * a
}

/// the allocation bytes of a one-subresource 2D texture, as WARP lays it out: rows of the
/// format's bytes aligned to 4 (multisampled: the samples multiplied into the row, aligned to
/// 32), the texture aligned to 64 KiB (kzwork/d3dbig probes, 192 one-sample and 162 multisample
/// measurements at the 4 GiB boundary)
pub fn texture2d_bytes(d: &Desc) -> u64 {
    let Some(f) = super::dxgifmt::format(d.fmt) else { return u64::MAX };
    let row = u64::from(f.row_bytes(d.w));
    let mut bytes = if d.count > 1 {
        aligned(row.saturating_mul(u64::from(d.count)), 32)
    } else {
        aligned(row, 4)
    }
    .saturating_mul(u64::from(f.rows(d.h)));
    // (MEASURED: NV12, P010 and P016 add their half-height chroma plane to the luma bytes)
    if (103..=105).contains(&d.fmt) {
        bytes = bytes.saturating_add(bytes / 2);
    }
    aligned(bytes, 1 << 16)
}

/// a one-subresource 2D texture WARP cannot allocate, though check_desc passed it: its
/// creation-only HRESULT
pub fn allocation_refused(dev: Dev, d: &Desc) -> Option<u32> {
    // (MEASURED, WARP: a multisampled texture past the level's sizes is invalid at creation,
    // however small; a one-subresource texture is made while its allocation is below the
    // architecture's limit. x86-64's limit is 4 GiB exactly. x86 answers out of memory from
    // there down through an address-space-dependent zone — 1.625 GiB succeeded on every
    // measured run, 1.75 GiB failed on every one and both answers appeared between; the model
    // takes the middle of that zone, as DXGI_CHAIN_MEMORY does. big-make, big-make-huge and
    // the kzwork/d3dbig probes)
    if d.dim == 2 && d.mips == 1 && d.da == 1 {
        let bytes = texture2d_bytes(d);
        let past = past_level_size(dev, d);
        if past || bytes > 64 << 20 {
            hit(clause::D3DRES_DESC_BIGBYTES);
        }
        if d.count > 1 && past {
            return Some(E_INVALIDARG);
        }
        let limit = if super::arch() == 64 { 1u64 << 32 } else { 0x6c00_0000 };
        if bytes >= limit {
            return Some(E_OUTOFMEMORY);
        }
    }
    None
}

/// the creation of a description check_desc passed is refused all the same (what the check
/// alone, without a resource pointer, does not see): its HRESULT
pub fn create_refused(dev: Dev, d: &Desc) -> Option<u32> {
    // (MEASURED: a 2D default texture the CPU reads and renders to is one subresource,
    // tex-random-115, 121; the check alone passes it, tex-random-230; 1D ones are made,
    // tex-random-118, 247)
    // (Direct3D 10 makes them, d3d10res tex-random-33)
    if dev.d3d11() && d.dim == 2 && d.usage == 0 && d.cpu & 0x20000 != 0 && d.bind & BIND_RTV != 0 && (d.mips != 1 || d.da != 1) {
        hit(clause::D3DRES_DESC_CPURTV);
        return Some(E_INVALIDARG);
    }
    None
}

/// GetDesc's words of a resource
pub fn desc_words(dev: Dev, d: &Desc) -> Vec<u32> {
    match d.dim {
        1 => vec![d.w, d.mips, d.da, d.fmt, d.usage, d.bind, d.cpu, d.misc],
        2 => vec![d.w, d.h, d.mips, d.da, d.fmt, d.count, d.q, d.usage, d.bind, d.cpu, d.misc],
        3 => vec![d.w, d.h, d.da, d.mips, d.fmt, d.usage, d.bind, d.cpu, d.misc],
        _ if dev.d3d11() => vec![d.w, d.usage, d.bind, d.cpu, d.misc, d.q],
        _ => vec![d.w, d.usage, d.bind, d.cpu, d.misc],
    }
}

/// the union words a view dimension uses (as the executor prints them)
pub fn union_words(kind: u32, dim: u32) -> usize {
    let n: &[usize] = match kind {
        0 => &[0, 2, 2, 4, 2, 4, 0, 2, 2, 2, 4, 3],
        1 => &[0, 2, 1, 3, 1, 3, 0, 2, 3],
        2 => &[0, 1, 3, 1, 3, 0, 2],
        _ => &[0, 3, 1, 3, 1, 3, 0, 0, 3],
    };
    n.get(dim as usize).copied().unwrap_or(0)
}

/// the view dimensions a resource takes, by kind (0 srv 1 rtv 2 dsv 3 uav) (MEASURED: the
/// multisampled dimensions also view a single-sampled 2D texture, view-t2-rtv, view-t2a-srv,
/// view-cube-rtv)
fn view_dims(dev: Dev, kind: u32, d: &Desc) -> &'static [u32] {
    let ms = d.count > 1;
    let cube = d.misc & 4 != 0;
    match (d.dim, kind) {
        // (MEASURED: Direct3D 10 takes BUFFEREX and buffer render targets too, d3d10res
        // view-b-srv, view-b-bufex)
        (4, 0) => &[1, 11],
        (4, 1 | 3) => &[1],
        (1, 0 | 1 | 3) => &[2, 3],
        (1, 2) => &[1, 2],
        (2, 0) if ms => &[6, 7],
        (2, 1) if ms => &[6, 7],
        (2, 2) if ms => &[5, 6],
        // (Direct3D 10: no multisampled shader resource view of a cube, d3d10res
        // view-dcube-srv; 10.0 no array of cubes)
        (2, 0) if cube && dev == Dev::D10 => &[4, 5, 9],
        (2, 0) if cube && !dev.d3d11() => &[4, 5, 9, 10],
        (2, 0) if cube => &[4, 5, 6, 7, 9, 10],
        (2, 0 | 1) => &[4, 5, 6, 7],
        (2, 2) => &[3, 4, 5, 6],
        (2, 3) if !ms => &[4, 5],
        (3, 0 | 1 | 3) => &[8],
        _ => &[],
    }
}

/// the description a view without one takes (MEASURED, view-*-nodesc): the whole resource in
/// its own format, an array dimension for an array (a 1D one too, even of one slice), a cube
/// for a shader resource of a cube (an array of cubes from 12 slices)
pub fn default_view(dev: Dev, kind: u32, d: &Desc) -> Option<Vec<u32>> {
    hit(clause::D3DRES_VIEW_DEFAULT);
    let arr = d.dim != 3 && d.da > 1;
    let (dim, u): (u32, Vec<u32>) = match (d.dim, kind) {
        (4, _) => return None,
        (1, 2) => (if arr { 2 } else { 1 }, vec![0, 0, d.da]),
        (1, 0) => (if arr { 3 } else { 2 }, vec![0, d.mips, 0, d.da]),
        (1, _) => (if arr { 3 } else { 2 }, vec![0, 0, d.da]),
        (2, 0) if d.misc & 4 != 0 => (if d.da > 6 { 10 } else { 9 }, vec![0, d.mips, 0, d.da / 6]),
        (2, 2) if d.count > 1 => (if arr { 6 } else { 5 }, vec![0, d.da]),
        (2, 2) => (if arr { 4 } else { 3 }, vec![0, 0, d.da]),
        (2, _) if d.count > 1 => (if arr { 7 } else { 6 }, vec![0, d.da]),
        (2, 0) => (if arr { 5 } else { 4 }, vec![0, d.mips, 0, d.da]),
        (2, _) => (if arr { 5 } else { 4 }, vec![0, 0, d.da]),
        (3, 0) => (8, vec![0, d.mips]),
        (3, _) => (8, vec![0, 0, d.da]),
        _ => return None,
    };
    let mut w = vec![d.fmt, dim];
    if kind == 2 && dev.d3d11() {
        w.push(0);
    }
    w.extend(u);
    Some(w)
}

/// what check_view takes from the format tables for a view format and its resource's format:
/// whether the view's is known, its bits an element, whether it is typeless, whether the
/// resource's is, whether the two are of one typeless group, whether the resource's is a 32-bit
/// typeless one of one-texel elements (an R32_FLOAT, R32_UINT or R32_SINT UAV views it: typed
/// UAV loads, view-t2tl-uav), the view format's support bits
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewFacts {
    pub known: bool,
    pub bits: u32,
    pub typeless: bool,
    pub res_typeless: bool,
    pub same_group: bool,
    pub res_tl32: bool,
    pub s: u32,
}

/// the format a view names: its description's first word, the resource's when that is 0 (or
/// when the view has no description)
pub fn view_format(d: &Desc, words: Option<&[u32]>) -> u32 {
    match words.and_then(|w| w.first()) {
        Some(&f) if f != 0 => f,
        _ => d.fmt,
    }
}

/// the format tables' facts for a view of format `f` of a resource described by `d`
pub fn view_facts(dev: Dev, d: &Desc, f: u32) -> ViewFacts {
    use super::dxgifmt::{format, Num};
    let typeless = |x: u32| format(x).is_some_and(|x| x.num == Num::Typeless);
    ViewFacts {
        known: format(f).is_some(),
        bits: format(f).map_or(0, |x| x.bits),
        typeless: typeless(f),
        res_typeless: typeless(d.fmt),
        same_group: super::d3dres::group(f) == super::d3dres::group(d.fmt),
        res_tl32: format(d.fmt).is_some_and(|x| x.num == Num::Typeless && x.bits == 32 && x.bw == 1),
        s: support(dev, f).2,
    }
}

/// Ok(GetDesc's words) or Err(the HRESULT) for a view of `kind` (0 srv 1 rtv 2 dsv 3 uav)
pub fn check_view(dev: Dev, kind: u32, r: &Resource, words: Option<&[u32]>, check: bool) -> Res<Result<Vec<u32>, u32>> {
    Ok(check_view_with(dev, kind, &r.d, words, check, &view_facts(dev, &r.d, view_format(&r.d, words))))
}

/// D3DRES.VIEW: check_view of a view whose formats have these facts (the rule
/// spec/lean/Kikizake/D3d11/View.lean proves its clauses of)
pub fn check_view_with(dev: Dev, kind: u32, d: &Desc, words: Option<&[u32]>, check: bool, fx: &ViewFacts) -> Result<Vec<u32>, u32> {
    hit(clause::D3DRES_VIEW);
    let bad = Err(E_INVALIDARG);
    // (the bind flag and the support bit of the kind)
    let (need, kind_bit) = match kind {
        0 => (BIND_SRV, 0x100),
        1 => (BIND_RTV, 0x4000),
        2 => (BIND_DSV, 0x10000),
        3 => (BIND_UAV, 0x200_0000),
        _ => return bad,
    };
    if d.bind & need == 0 {
        return bad;
    }
    let Some(mut w) = words.map(|w| w.to_vec()).or_else(|| default_view(dev, kind, d)) else { return bad };
    let head = if kind == 2 && dev.d3d11() { 3 } else { 2 };
    w.resize(head + 4, 0);
    // the format: unknown takes the resource's; a typeless resource's views name one of its group
    if w[0] == 0 {
        w[0] = d.fmt;
    }
    let f = w[0];
    if !fx.known {
        return bad;
    }
    // (MEASURED, WARP: probe-filter-fmt107, -fmt108, -fmt109) a packed YUV texture's (YUY2,
    // Y210, Y216) view in its own format is refused
    if matches!(f, 107..=109) && d.dim != 4 {
        hit(clause::D3DRES_VIEW_YUY2);
        return bad;
    }
    let raw_buf = d.dim == 4 && d.misc & 0x20 != 0;
    if d.dim == 4 {
        hit(clause::D3DRES_VIEW_BUF);
    } else if f != d.fmt && !(fx.res_typeless && fx.same_group) && !(kind == 3 && (41..=43).contains(&f) && fx.res_tl32) {
        return bad;
    }
    let dim = w[1];
    // (MEASURED: Direct3D 10 makes BUFFEREX views of a plain buffer as 11 does, view-b-bufex)
    if dim == 11 && !dev.d3d11() && d.misc & 0x20 == 0 {
        hit(clause::D3DRES_VIEW_BUFEX10);
    }
    // (the 11 depth stencil view's flags: READ_ONLY_DEPTH, READ_ONLY_STENCIL)
    if head == 3 && w[2] & !3 != 0 {
        return bad;
    }
    if !view_dims(dev, kind, d).contains(&dim) {
        return bad;
    }
    // (the BUFFEREX RAW flag: an R32_TYPELESS view of a raw buffer)
    let rawview = kind == 0 && dim == 11 && w[head + 2] & 1 != 0 || kind == 3 && dim == 1 && w[head + 2] & 1 != 0;
    if fx.typeless && !(rawview && f == 39) {
        return bad;
    }
    if rawview && !(raw_buf && f == 39) {
        return bad;
    }
    // (a UAV's APPEND and COUNTER flags: a structured buffer's, view-braw-uav)
    if kind == 3 && dim == 1 && (w[head + 2] & !7 != 0 || w[head + 2] & 6 != 0 && d.misc & 0x40 == 0) {
        return bad;
    }
    // the format's support for the kind of view
    // (MEASURED: a buffer view's format has the BUFFER bit, view-b-srv, view-braw-rtv)
    let s = fx.s;
    let bit = kind_bit | if d.dim == 4 { 1 } else { 0 };
    if !rawview && s & bit != bit {
        return bad;
    }
    let u = &mut w[head..];
    // (a range: the first and a count, -1 for the rest; MEASURED: view-t2a-srv, view-t2tl-uav)
    let range = |first: u32, n: &mut u32, total: u32| -> bool {
        if *n == 0xffff_ffff && first < total {
            *n = total - first;
        }
        first < total && *n != 0 && n.checked_add(first).is_some_and(|e| e <= total)
    };
    let (mips, arr) = (d.mips, if d.dim == 3 { 1 } else { d.da });
    let ok = match (kind, dim) {
        (0 | 1 | 3, 1) | (0, 11) if d.dim == 4 => {
            // (buffers: elements of the view's format; raw views count 32-bit words)
            let el = if rawview { 4 } else { fx.bits / 8 };
            // (MEASURED: a count of -1 is no "rest" for a buffer, view-b-bufex)
            el != 0 && u[1] != 0xffff_ffff && { let (a, mut b) = (u[0], u[1]); let o = range(a, &mut b, d.w / el); u[1] = b; o }
        }
        (0, 2 | 4 | 8 | 9) => { let (a, mut b) = (u[0], u[1]); let o = range(a, &mut b, mips); u[1] = b; o }
        (0, 3 | 5) => {
            let (a, mut b, c, mut e) = (u[0], u[1], u[2], u[3]);
            let o = range(a, &mut b, mips) && range(c, &mut e, arr);
            u[1] = b;
            u[3] = e;
            o
        }
        (0, 10) => {
            let (a, mut b, c, mut e) = (u[0], u[1], u[2], u[3]);
            if e == 0xffff_ffff && c < arr {
                e = (arr - c) / 6;
            }
            let o = range(a, &mut b, mips) && e != 0 && e.checked_mul(6).and_then(|x| x.checked_add(c)).is_some_and(|x| x <= arr);
            u[1] = b;
            u[3] = e;
            o
        }
        (0 | 1, 6) | (2, 5) => true,
        (0 | 1, 7) | (2, 6) => { let (a, mut b) = (u[0], u[1]); let o = range(a, &mut b, arr); u[1] = b; o }
        (1 | 3, 2 | 4) | (2, 1 | 3) => u[0] < mips,
        (1 | 3, 3 | 5) | (2, 2 | 4) => { let (a, b, mut c) = (u[0], u[1], u[2]); let o = a < mips && range(b, &mut c, arr); u[2] = c; o }
        (1 | 3, 8) => {
            let (a, b, mut c) = (u[0], u[1], u[2]);
            let o = a < mips && range(b, &mut c, (d.da >> a.min(31)).max(1));
            u[2] = c;
            o
        }
        _ => false,
    };
    if !ok {
        return bad;
    }
    // (MEASURED, WARP: a multisampled depth stencil view of a single-sampled array is out of
    // memory when made: 11 2DMS, view-dcube-dsv; 10 2DMSARRAY, d3d10res view-dcube-dsv (its
    // 2DMS is made, view-d2tl-dsv))
    if kind == 2 && dim == if dev.d3d11() { 5 } else { 6 } && d.count == 1 && d.da > 1 && !check {
        hit(clause::D3DRES_VIEW_DSVMS);
        return Err(0x8007_000e);
    }
    w.truncate(head + union_words(kind, dim));
    Ok(w)
}

/// the staging copy of subresource `sub` that `read` makes is refused: its HRESULT (the copy is
/// created as any staging texture is, so a mip smaller than a block is refused)
pub fn staging_refused(dev: Dev, r: &Resource, sub: u32) -> Res<Option<u32>> {
    let d = r.d;
    if d.dim == 4 {
        return Ok(None);
    }
    let m = sub % d.mips;
    let s = Desc {
        w: (d.w >> m).max(1),
        h: if d.dim == 1 { 1 } else { (d.h >> m).max(1) },
        da: if d.dim == 3 { (d.da >> m).max(1) } else { 1 },
        mips: 1,
        usage: 3,
        bind: 0,
        cpu: 0x20000,
        misc: 0,
        count: 1,
        q: 0,
        ..d
    };
    Ok(check_desc(dev, &s, false)?.err())
}
