//! Direct3D 1, 2, 3 and 7 (immediate mode through DirectDraw): the device list, which devices a
//! version makes, render states, Clear, and pretransformed triangles drawn by each device: the
//! software rasterizers (RGB, MMX), the HAL and T&L HAL (WARP behind them on Windows' runner)
//! and the ramp device.
//!
//! Direct3D 7 and older are no longer documented on Microsoft Learn (only DirectDraw is): the
//! clauses come from the DirectX 7 SDK's rules as they still hold (spec/d3d7.txt) and from
//! Windows' answers (golden d3d7, d3d7rast, d3d7shade, d3d7edge, d3d7dev). The device list and
//! the render state defaults are measured tables (src/model/d3d7.txt).
//!
//! Everything a case names is parsed into the types below first (versions, devices, formats,
//! depths, render states, compare functions, blend factors), so that each rule is a match over
//! all of a type's values.

use super::{Fail, Res, d3dim::Clip};
use crate::case::{num, Op};
use crate::spec::{clause, hit, open};

const TABLES: &str = include_str!("d3d7.txt");

pub const E_NOINTERFACE: u32 = 0x8000_4002;
pub const E_INVALIDARG: u32 = 0x8007_0057;
pub const DDERR_UNSUPPORTED: u32 = 0x8000_4001;
pub const DDERR_INVALIDPIXELFORMAT: u32 = 0x8876_0091;
pub const DDERR_NOPALETTEATTACHED: u32 = 0x8876_023c;
pub const D3DERR_ZBUFFER_NOTPRESENT: u32 = 0x8876_0816;

/// the interface version a case asks for
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ver {
    V1,
    V2,
    V3,
    V7,
}

impl Ver {
    pub const ALL: [Ver; 4] = [Ver::V1, Ver::V2, Ver::V3, Ver::V7];
    pub fn parse(v: i64) -> Option<Ver> {
        match v {
            1 => Some(Ver::V1),
            2 => Some(Ver::V2),
            3 => Some(Ver::V3),
            7 => Some(Ver::V7),
            _ => None,
        }
    }
    pub fn number(self) -> u32 {
        match self {
            Ver::V1 => 1,
            Ver::V2 => 2,
            Ver::V3 => 3,
            Ver::V7 => 7,
        }
    }
}

/// the versions whose devices draw (version 1 devices have no render states, Clear or
/// DrawPrimitive here)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DrawVer {
    V2,
    V3,
    V7,
}

impl From<DrawVer> for Ver {
    fn from(v: DrawVer) -> Ver {
        match v {
            DrawVer::V2 => Ver::V2,
            DrawVer::V3 => Ver::V3,
            DrawVer::V7 => Ver::V7,
        }
    }
}

/// the device GUIDs the executor knows
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dev {
    Rgb,
    Hal,
    Tnl,
    Ref,
    Mmx,
    Ramp,
    Null,
}

impl Dev {
    pub fn parse(s: &str) -> Option<Dev> {
        match s {
            "rgb" => Some(Dev::Rgb),
            "hal" => Some(Dev::Hal),
            "tnl" => Some(Dev::Tnl),
            "ref" => Some(Dev::Ref),
            "mmx" => Some(Dev::Mmx),
            "ramp" => Some(Dev::Ramp),
            "null" => Some(Dev::Null),
            _ => None,
        }
    }
}

/// how a device that exists draws
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    /// the RGB and MMX rasterizers: fixed point, truncation, dithering
    Soft { mmx: bool },
    /// the HAL and the T&L HAL: floats, rounding, no dithering
    Hw { tnl: bool },
    /// the ramp (palette) device
    Ramp,
}

/// the render target's pixel format
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fmt {
    P8,
    R565,
    R555,
    R24,
    X32,
}

impl Fmt {
    pub const ALL: [Fmt; 5] = [Fmt::P8, Fmt::R565, Fmt::R555, Fmt::R24, Fmt::X32];
    pub fn parse(s: &str) -> Option<Fmt> {
        match s {
            "8" => Some(Fmt::P8),
            "565" => Some(Fmt::R565),
            "555" => Some(Fmt::R555),
            "24" => Some(Fmt::R24),
            "32" => Some(Fmt::X32),
            _ => None,
        }
    }
    pub fn bytes(self) -> usize {
        match self {
            Fmt::P8 => 1,
            Fmt::R565 | Fmt::R555 => 2,
            Fmt::R24 => 3,
            Fmt::X32 => 4,
        }
    }
    /// the bits of r, g and b
    pub fn bits(self) -> [u32; 3] {
        match self {
            Fmt::R565 => [5, 6, 5],
            Fmt::R555 => [5, 5, 5],
            Fmt::P8 | Fmt::R24 | Fmt::X32 => [8, 8, 8],
        }
    }
    /// where r, g and b sit
    fn shifts(self) -> [u32; 3] {
        match self {
            Fmt::R565 => [11, 5, 0],
            Fmt::R555 => [10, 5, 0],
            Fmt::P8 | Fmt::R24 | Fmt::X32 => [16, 8, 0],
        }
    }
    fn pack(self, q: [u32; 3]) -> u32 {
        let s = self.shifts();
        q[0] << s[0] | q[1] << s[1] | q[2] << s[2]
    }
    /// a pixel's channels as 8 bits each (r, g, b), the low bits 0
    pub fn channels(self, p: u32) -> [u32; 3] {
        let (s, b) = (self.shifts(), self.bits());
        [0, 1, 2].map(|i| (p >> s[i] & ((1 << b[i]) - 1)) << (8 - b[i]))
    }
}

/// the z-buffer's depth
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Depth {
    Z16,
    Z24,
    Z32,
}

impl Depth {
    pub fn parse(s: &str) -> Option<Depth> {
        match s {
            "z16" => Some(Depth::Z16),
            "z24" => Some(Depth::Z24),
            "z32" => Some(Depth::Z32),
            _ => None,
        }
    }
    pub fn bytes(self) -> usize {
        match self {
            Depth::Z16 => 2,
            Depth::Z24 => 3,
            Depth::Z32 => 4,
        }
    }
    pub fn max(self) -> u32 {
        match self {
            Depth::Z16 => 0xffff,
            Depth::Z24 => 0xff_ffff,
            Depth::Z32 => u32::MAX,
        }
    }
}

/// the render states the drawing reads (D3DRENDERSTATETYPE)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rs {
    ZEnable,
    FillMode,
    ShadeMode,
    ZWriteEnable,
    AlphaTestEnable,
    SrcBlend,
    DestBlend,
    CullMode,
    ZFunc,
    AlphaRef,
    AlphaFunc,
    DitherEnable,
    AlphaBlendEnable,
    FogEnable,
    SpecularEnable,
    FogColor,
    LastPixel,
    FogStart,
    FogEnd,
    FogDensity,
    FogVertexMode,
}

impl Rs {
    pub const fn id(self) -> i64 {
        match self {
            Rs::ZEnable => 7,
            Rs::FillMode => 8,
            Rs::ShadeMode => 9,
            Rs::ZWriteEnable => 14,
            Rs::AlphaTestEnable => 15,
            Rs::SrcBlend => 19,
            Rs::DestBlend => 20,
            Rs::CullMode => 22,
            Rs::ZFunc => 23,
            Rs::AlphaRef => 24,
            Rs::AlphaFunc => 25,
            Rs::DitherEnable => 26,
            Rs::AlphaBlendEnable => 27,
            Rs::FogEnable => 28,
            Rs::SpecularEnable => 29,
            Rs::FogColor => 34,
            Rs::LastPixel => 16,
            Rs::FogStart => 36,
            Rs::FogEnd => 37,
            Rs::FogDensity => 38,
            Rs::FogVertexMode => 140,
        }
    }
}

/// D3DCMPFUNC
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmp {
    Never,
    Less,
    Equal,
    LessEqual,
    Greater,
    NotEqual,
    GreaterEqual,
    Always,
}

impl Cmp {
    pub const ALL: [Cmp; 8] = [Cmp::Never, Cmp::Less, Cmp::Equal, Cmp::LessEqual, Cmp::Greater, Cmp::NotEqual, Cmp::GreaterEqual, Cmp::Always];
    pub fn parse(v: u32) -> Option<Cmp> {
        match v {
            1 => Some(Cmp::Never),
            2 => Some(Cmp::Less),
            3 => Some(Cmp::Equal),
            4 => Some(Cmp::LessEqual),
            5 => Some(Cmp::Greater),
            6 => Some(Cmp::NotEqual),
            7 => Some(Cmp::GreaterEqual),
            8 => Some(Cmp::Always),
            _ => None,
        }
    }
    /// whether `new` passes against `old`
    pub fn passes<T: PartialOrd>(self, new: T, old: T) -> bool {
        match self {
            Cmp::Never => false,
            Cmp::Less => new < old,
            Cmp::Equal => new == old,
            Cmp::LessEqual => new <= old,
            Cmp::Greater => new > old,
            Cmp::NotEqual => new != old,
            Cmp::GreaterEqual => new >= old,
            Cmp::Always => true,
        }
    }
}

/// whether a z value passes the test
pub fn ztest_drawn(f: Cmp, zv: u32, old: u32) -> bool {
    f.passes(zv, old)
}

/// the z-buffer value after the test
pub fn ztest_depth(f: Cmp, zv: u32, old: u32, write: bool) -> u32 {
    if ztest_drawn(f, zv, old) && write { zv } else { old }
}

/// D3DBLEND
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Factor {
    Zero,
    One,
    SrcColor,
    InvSrcColor,
    SrcAlpha,
    InvSrcAlpha,
    DestAlpha,
    InvDestAlpha,
    DestColor,
    InvDestColor,
    SrcAlphaSat,
    BothSrcAlpha,
    BothInvSrcAlpha,
}

impl Factor {
    pub const ALL: [Factor; 13] = [Factor::Zero, Factor::One, Factor::SrcColor, Factor::InvSrcColor, Factor::SrcAlpha, Factor::InvSrcAlpha, Factor::DestAlpha, Factor::InvDestAlpha, Factor::DestColor, Factor::InvDestColor, Factor::SrcAlphaSat, Factor::BothSrcAlpha, Factor::BothInvSrcAlpha];
    pub fn parse(v: u32) -> Option<Factor> {
        match v {
            1 => Some(Factor::Zero),
            2 => Some(Factor::One),
            3 => Some(Factor::SrcColor),
            4 => Some(Factor::InvSrcColor),
            5 => Some(Factor::SrcAlpha),
            6 => Some(Factor::InvSrcAlpha),
            7 => Some(Factor::DestAlpha),
            8 => Some(Factor::InvDestAlpha),
            9 => Some(Factor::DestColor),
            10 => Some(Factor::InvDestColor),
            11 => Some(Factor::SrcAlphaSat),
            12 => Some(Factor::BothSrcAlpha),
            13 => Some(Factor::BothInvSrcAlpha),
            _ => None,
        }
    }
}

/// D3DCULL
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cull {
    None,
    Cw,
    Ccw,
}

/// whether a triangle of signed screen area is culled
pub fn culled(cull: Cull, area: i128) -> bool {
    match cull {
        Cull::None => false,
        Cull::Ccw => area < 0,
        Cull::Cw => area > 0,
    }
}

/// whether a triangle z is inside the range a drawer rasterizes
pub fn z_range_drawn(z: f32, tnl: bool) -> bool {
    (0.0..=1.0).contains(&z) && (z != 1.0 || tnl)
}

/// D3DFILLMODE
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fill {
    Point,
    Wireframe,
    Solid,
}

/// the render target: pixels and the z-buffer's values
#[derive(Clone)]
struct Target {
    w: i64,
    h: i64,
    fmt: Fmt,
    px: Vec<u32>,
    /// The bytes of 24-bit row padding a pixel spanning two rows can read and write.
    color_pad: Vec<[u8; 2]>,
    depth: Option<Depth>,
    z: Vec<u32>,
    /// Up to three extra depth samples in each pitched row.
    z_pad: Vec<[u32; 3]>,
}

/// a device that was made
struct Device {
    /// whether a span has written past the surface's end (the ramp device's dies of it when
    /// released)
    heap: Heap,
    family: Family,
    /// the interface version that made it: 1 to 3 run d3dim.dll, 7 d3dim700.dll
    ver: Ver,
    rt: Target,
    viewport: Option<Clip>,
    /// the ramp device's span buffer (crate::model::ramp)
    spans: crate::model::ramp::Spans,
}

/// the memory after a ramp target
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Heap {
    Intact,
    Overrun,
}

#[derive(Default)]
pub struct D3d7 {
    ver: Option<Ver>,
    dev: Option<Device>,
    rs: std::collections::BTreeMap<i64, u32>,
}

/// the front end's screen position of a D3DFVF_XYZ vertex is its exact place plus this, in f32
const XYZ_NUDGE: f32 = 1.0e-6;

/// The executor stores a LONG coordinate in a TL vertex as FLOAT pixels.
fn px16(v: i64) -> Res<f32> {
    let value = i32::try_from(v).ok().ok_or(Fail::Bad)?;
    Ok(crate::model::gppath::to32(crate::model::gdiplus::Round::Nearest, f64::from(value)) / 16.0)
}
fn vertex_coord(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|s| crate::case::windows_long(s)).map(i64::from).ok_or(Fail::Bad)
}
fn n(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}

/// a 32-bit value of a case token (colors, states; negative numbers as their two's complement)
fn n32(op: &Op, i: usize) -> Res<u32> {
    let v = n(op, i)?;
    u32::try_from(v).or_else(|_| i32::try_from(v).map(i32::cast_unsigned)).map_err(|_| Fail::Bad)
}

/// a color list "c" or "c0/c1/c2"
/// a line's colours: one, or one an end (c0/c1)
fn line_colors(s: &str) -> Res<[u32; 2]> {
    let cs: Vec<u32> = s.split('/').map(|c| num(c).and_then(|v| u32::try_from(v).ok()).ok_or(Fail::Bad)).collect::<Res<_>>()?;
    match cs.as_slice() {
        &[c] => Ok([c; 2]),
        &[a, b] => Ok([a, b]),
        _ => Err(Fail::Bad),
    }
}

fn colors(s: &str) -> Res<[u32; 3]> {
    let cs: Vec<u32> = s.split('/').map(|c| num(c).and_then(|v| u32::try_from(v).ok()).ok_or(Fail::Bad)).collect::<Res<_>>()?;
    match cs.as_slice() {
        &[c] => Ok([c; 3]),
        &[a, b, c] => Ok([a, b, c]),
        _ => Err(Fail::Bad),
    }
}

// Only the included measured table is authoritative. Build the dense lookup at
// compile time. A missing value still records the first matching row,
// including an error or malformed value.
#[derive(Clone, Copy)]
enum RsEntry {
    Unseen,
    Missing,
    Value(u32),
}

type RsRow = [RsEntry; 256];

struct RsDefaults {
    v1: RsRow,
    v2: RsRow,
    v3: RsRow,
    v7: RsRow,
    // An unexpected key outside the dense domain must retain the original
    // lookup semantics, not silently turn a future measured state into an error.
    extended: bool,
}

const fn table_line(text: &[u8]) -> (&[u8], &[u8]) {
    let mut n = 0usize;
    let mut remaining = text;
    while let Some((&byte, tail)) = remaining.split_first() {
        if byte == b'\n' {
            let (line, _) = text.split_at(n);
            let line = match line {
                [head @ .., b'\r'] => head,
                _ => line,
            };
            return (line, tail);
        }
        n = n.wrapping_add(1);
        remaining = tail;
    }
    (text, &[])
}

// The old format! key is canonical decimal followed by exactly one space.
// Other spellings cannot match a dense lookup key.
const fn table_state(text: &[u8]) -> Option<(u8, &[u8])> {
    let Some((&first, mut remaining)) = text.split_first() else { return None };
    if first == b'0' {
        return match remaining {
            [b' ', tail @ ..] => Some((0, tail)),
            _ => None,
        };
    }
    if !first.is_ascii_digit() {
        return None;
    }
    let mut state = first.wrapping_sub(b'0');
    while let Some((&byte, tail)) = remaining.split_first() {
        if byte == b' ' {
            return Some((state, tail));
        }
        if !byte.is_ascii_digit() {
            return None;
        }
        let Some(multiple) = state.checked_mul(10) else { return None };
        let Some(value) = multiple.checked_add(byte.wrapping_sub(b'0')) else { return None };
        state = value;
        remaining = tail;
    }
    None
}

// u32::from_str_radix accepts an optional leading plus, either hex case,
// and leading zeros, but no whitespace, minus, empty value or overflow.
const fn table_hex(mut text: &[u8]) -> Option<u32> {
    if let [b'+', tail @ ..] = text {
        text = tail;
    }
    if text.is_empty() {
        return None;
    }
    let mut value = 0u32;
    while let Some((&byte, tail)) = text.split_first() {
        let digit = match byte {
            b'0'..=b'9' => byte.wrapping_sub(b'0'),
            b'a'..=b'f' => byte.wrapping_sub(b'a').wrapping_add(10),
            b'A'..=b'F' => byte.wrapping_sub(b'A').wrapping_add(10),
            _ => return None,
        };
        let Some(multiple) = value.checked_mul(16) else { return None };
        let Some(next) = multiple.checked_add(u32::from_le_bytes([digit, 0, 0, 0])) else { return None };
        value = next;
        text = tail;
    }
    Some(value)
}

const fn compile_rs_defaults(mut text: &[u8]) -> RsDefaults {
    let mut result = RsDefaults {
        v1: [RsEntry::Unseen; 256], v2: [RsEntry::Unseen; 256],
        v3: [RsEntry::Unseen; 256], v7: [RsEntry::Unseen; 256],
        extended: false,
    };
    while !text.is_empty() {
        let (line, tail) = table_line(text);
        text = tail;
        let (row, value) = match line {
            [b'r', b's', b' ', b'1', b' ', tail @ ..] => (&mut result.v1, tail),
            [b'r', b's', b' ', b'2', b' ', tail @ ..] => (&mut result.v2, tail),
            [b'r', b's', b' ', b'3', b' ', tail @ ..] => (&mut result.v3, tail),
            [b'r', b's', b' ', b'7', b' ', tail @ ..] => (&mut result.v7, tail),
            _ => continue,
        };
        let Some((state, value)) = table_state(value) else {
            result.extended = true;
            continue;
        };
        let mut index = [0; std::mem::size_of::<usize>()];
        let [low, ..] = &mut index;
        *low = state;
        let (_, tail) = row.split_at_mut(usize::from_le_bytes(index));
        let Some(slot) = tail.first_mut() else { continue };
        if matches!(slot, RsEntry::Unseen) {
            let parsed = match value {
                [b'=', b' ', hex @ ..] => table_hex(hex),
                _ => None,
            };
            *slot = match parsed {
                Some(value) => RsEntry::Value(value),
                None => RsEntry::Missing,
            };
        }
    }
    result
}

static RS_DEFAULTS: RsDefaults = compile_rs_defaults(TABLES.as_bytes());

fn rs_default_from(defaults: &RsDefaults, source: &str, ver: Ver, st: i64) -> Option<u32> {
    let row = match ver {
        Ver::V1 => &defaults.v1,
        Ver::V2 => &defaults.v2,
        Ver::V3 => &defaults.v3,
        Ver::V7 => &defaults.v7,
    };
    if let Ok(index) = usize::try_from(st)
        && let Some(value) = row.get(index)
    {
        return match value {
            RsEntry::Value(value) => Some(*value),
            RsEntry::Unseen | RsEntry::Missing => None,
        };
    }
    if !defaults.extended {
        return None;
    }
    // Only for a future table with keys outside the dense domain; the current
    // measured table has none. Keep the old exact signed-key lookup here.
    let key = format!("rs {} {st} ", ver.number());
    let l = source.lines().find(|l| l.starts_with(&key))?;
    let v = &l[key.len()..];
    v.strip_prefix("= ").and_then(|h| u32::from_str_radix(h, 16).ok())
}

/// a render state's default (None: GetRenderState fails with E_INVALIDARG)
pub fn rs_default(ver: Ver, st: i64) -> Option<u32> {
    rs_default_from(&RS_DEFAULTS, TABLES, ver, st)
}

#[cfg(test)]
#[test]
fn compiled_rs_defaults_keep_first_match_and_malformed_values() {
    // The first row wins even if it was an hr or an invalid value. Noncanonical
    // spellings do not match a formatted key, and extended signed keys keep the
    // exact old behavior instead of being truncated or aliased.
    const SOURCE: &str = "rs 2 5 hr 80070057\nrs 2 5 = 00000001\n\
        rs 2 6 = xyz\nrs 2 6 = 00000002\nrs 2 7 = +AB\r\nrs 2 8 = 100000000\n\
        rs 2 9 = -1\nrs 2 10 = \nrs 2 11 = 00000000000000000000000000fF\n\
        rs 2 12 = 01 \nrs 2 01 = ffffffff\nrs 2 +2 = 01\nrs 2 3 = 01\n\
        rs 2 -1 = 12345678\nrs 2 256 = 87654321\nrs 7 255 = 42\n\
        rs 1 20 = 00000021\nrs 3 4 = ff\r";
    static ACTUAL: RsDefaults = compile_rs_defaults(SOURCE.as_bytes());
    for ver in Ver::ALL {
        for state in (-2..=258).chain([i64::MIN, i64::MAX]) {
            let key = format!("rs {} {state} ", ver.number());
            let expected = SOURCE.lines().find_map(|line| line.strip_prefix(&key))
                .and_then(|value| value.strip_prefix("= "))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok());
            assert_eq!(rs_default_from(&ACTUAL, SOURCE, ver, state), expected, "{ver:?} {state}");
        }
    }
    assert!(ACTUAL.extended);
    assert!(!RS_DEFAULTS.extended);
}

/// ARGB to a software target's pixel: MEASURED (clear golden, d3d7dev color-*: every value of
/// each channel, versions 2, 3, 7, RGB and MMX, Clear and flat triangles) each channel's top bits,
/// 0 elsewhere (no alpha in the target)
pub fn pixel(fmt: Fmt, c: u32) -> u32 {
    let b = fmt.bits();
    fmt.pack([(c >> 16 & 255) >> (8 - b[0]), (c >> 8 & 255) >> (8 - b[1]), (c & 255) >> (8 - b[2])])
}

/// an 8-bit channel to `bits` by rounding: round(v · max / 255)
fn round_to(v: u32, bits: u32) -> u32 {
    (v * ((1 << bits) - 1) + 127) / 255
}

/// ARGB to a HAL target's pixel: MEASURED (d3d7dev color-*: every value of each channel, HAL and
/// T&L HAL, Clear and flat triangles) round(v · max / 255) per channel
pub fn pixel_hw(fmt: Fmt, c: u32) -> u32 {
    let b = fmt.bits();
    fmt.pack([round_to(c >> 16 & 255, b[0]), round_to(c >> 8 & 255, b[1]), round_to(c & 255, b[2])])
}

/// the specular color added to one channel, saturating
pub fn add_specular(c: u32, s: u32) -> u32 {
    (c + s).min(255)
}

/// software vertex fog of one channel in 256ths
pub fn fog_channel_soft(c: u32, f: u32, fv: u32) -> u32 {
    (c * f + fv * (255 - f)) >> 8
}

/// the HAL's vertex fog of one channel in floats, rounded
pub fn fog_channel_hw(c: u32, f: u32, fv: u32) -> u32 {
    ((f64::from(c) * f64::from(f) + f64::from(fv) * f64::from(255 - f)) / 255.0).round() as u32
}

/// the HAL's Clear pixel: rounded color plus the alpha bits the target keeps
pub fn clear_pixel_hw(fmt: Fmt, c: u32) -> u32 {
    pixel_hw(fmt, c)
        | match fmt {
            Fmt::X32 => c & 0xff00_0000,
            Fmt::R555 => (c >> 31) << 15,
            Fmt::P8 | Fmt::R565 | Fmt::R24 => 0,
        }
}

/// Clear's z value: MEASURED (clearz golden, z = 0, 1/1000, ..., 1 into 16 and 32 bits; d3d7dev
/// zrange: every device) the float z times the largest value, in float, rounded to nearest, at
/// most the largest value
pub fn clear_z(depth: Depth, z: f32) -> u32 {
    let max = depth.max();
    let v = f64::from(z * max as f32) + 0.5;
    if v >= f64::from(max) { max } else { v as u32 }
}

/// x rounded toward zero to a float (the software rasterizers run the FPU in single precision,
/// chopping)
fn chop_f32(x: f64) -> f32 {
    let f = x as f32;
    if f64::from(f).abs() > x.abs() { f32::from_bits(f.to_bits() - 1) } else { f }
}

/// a software triangle's z value (constant over it): MEASURED (zsweep golden: 144 z values, every
/// 7/1000 from 0 to 1, into 16 and 32 bits, all exact; zcover: 0.3, 0.5, 0.6; d3d7shade zfunc-*;
/// d3d7dev zrange and zhist: the low byte of 32-bit z after clears to 0.5 and 1) z · 2^32 less 1
/// in single precision rounded toward zero, at least 0: all 32 bits of it (32 bits; the write
/// keeps the low byte's set bits, tri_z_write) or its top 16 (16 bits)
pub fn tri_z(depth: Depth, z: f32) -> u32 {
    let x = f64::from(chop_f32(f64::from(z) * 4_294_967_296.0 - 1.0)).clamp(0.0, f64::from(u32::MAX)) as u32;
    match depth {
        Depth::Z16 => x >> 16,
        Depth::Z24 | Depth::Z32 => x,
    }
}

/// the z a software triangle writes over `old`: MEASURED (d3d7dev zhist: every 32-bit z written
/// over 1's 0xffffffff ends in 0xff, zrange: over 0.5's 0x80000000 as tri_z) 32 bits keep the
/// old low byte's set bits
pub fn tri_z_write(depth: Depth, z: f32, old: u32) -> u32 {
    match depth {
        Depth::Z16 => tri_z(depth, z),
        Depth::Z24 | Depth::Z32 => tri_z(depth, z) | (old & 0xff),
    }
}

/// a HAL triangle's z value: MEASURED (d3d7dev zrange, d3d7shade zfunc-*: z16) z · 65535 in
/// float, rounded to nearest even
pub fn tri_z_hw(z: f32) -> u32 {
    (z * 65535.0f32).round_ties_even().clamp(0.0, 65535.0) as u32
}

/// the ordered dither matrix of the software rasterizers, 16 levels: MEASURED (d3d7shade
/// dither-*: 256 grays and random colors at every position, 565 and 555, RGB and MMX, where
/// whole values see only its halves; gdither-*: 22599 of 22599 Gouraud channels, and d3d7
/// shade-*, where the 8.8 fraction sees all 16)
const DITHER: [[u32; 4]; 4] = [[15, 3, 12, 0], [7, 11, 4, 8], [13, 1, 14, 2], [5, 9, 6, 10]];

/// an 8-bit channel dithered down to `bits` at (x, y)
pub fn dither(v: u32, bits: u32, x: i64, y: i64) -> u32 {
    dither_fix(Fix88::whole(v), bits, x, y)
}

/// a channel in 8.8 fixed point dithered down to `bits` at (x, y): (v · 2^bits + (16 · M + 15)
/// · 256) >> 16, M the matrix entry, at most the top value
pub fn dither_fix(v: Fix88, bits: u32, x: i64, y: i64) -> u32 {
    let (xi, yi) = (usize::try_from(x.rem_euclid(4)).unwrap_or(0), usize::try_from(y.rem_euclid(4)).unwrap_or(0));
    (((v.0 << bits) + (16 * DITHER[yi][xi] + 15) * 256) >> 16).min((1 << bits) - 1)
}

/// a color channel in 8.8 fixed point (0..=0xffff)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fix88(u32);

impl Fix88 {
    pub const fn whole(v: u32) -> Fix88 {
        Fix88(v << 8)
    }
    pub const fn int(self) -> u32 {
        self.0 >> 8
    }
    /// in 256ths
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// a shaded channel: its 8-bit value, and its fraction where the rasterizer's is known
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shade {
    /// (flat, or the software rasterizers' 8.8 Gouraud)
    Fix(Fix88),
    /// the 8-bit value only (the HAL's, or a Gouraud color of a triangle crossing the target)
    Int(u32),
}

impl Shade {
    fn int(self) -> u32 {
        match self {
            Shade::Fix(f) => f.int(),
            Shade::Int(v) => v,
        }
    }
}

impl D3d7 {
    fn state(&self, st: i64) -> Option<u32> {
        let v = self.ver?;
        self.rs.get(&st).copied().or_else(|| rs_default(v, st))
    }
    fn rs(&self, st: Rs) -> u32 {
        self.state(st.id()).unwrap_or(0)
    }

    /// the device released (a new interface or device, or the case's end): MEASURED (d3d7spill3,
    /// 4: exit 139 after the dump) the process dies when a ramp span wrote past the target's end
    pub fn release(&mut self) -> Res<()> {
        match self.dev.as_ref().map(|d| d.heap) {
            Some(Heap::Overrun) => Err(Fail::Crash),
            Some(Heap::Intact) | None => Ok(()),
        }
    }

    pub fn op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        let t = op.tok.as_slice();
        match t[0].as_str() {
            "d3d" => {
                let v = Ver::parse(n(op, 1)?).ok_or(Fail::Bad)?;
                self.release()?;
                *self = D3d7::default();
                // MEASURED: the x86-64 DirectDraw has no Direct3D interfaces
                hit(clause::D3D7_X64);
                if super::arch() == 64 {
                    out.push(format!("d3d qi {E_NOINTERFACE:08x}"));
                    return Ok(true);
                }
                hit(clause::D3D7_CREATE);
                self.ver = Some(v);
                out.push("d3d ok".into());
            }
            "d3denum" => {
                let caps = match t.get(1).map(String::as_str) {
                    None => false,
                    Some("caps") if t.len() == 2 => true,
                    _ => return Err(Fail::Bad),
                };
                let Some(v) = self.ver else {
                    out.push("nodev".into());
                    return Ok(true);
                };
                hit(clause::D3D7_ENUM);
                let key = format!("enum {} ", v.number());
                for l in TABLES.lines().filter_map(|l| l.strip_prefix(&key)) {
                    if caps || l.starts_with("dev ") {
                        out.push(l.to_string());
                    }
                }
            }
            "d3ddev" => return self.make_device(op, out),
            "d3dviewport" | "d3drs" | "d3dclear" | "d3dtri" | "d3dxyz" | "d3dline" | "d3dfill" | "d3ddump" | "d3dzdump" => return self.draw(op, out),
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn make_device(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        let t = op.tok.as_slice();
        let dev = t.get(1).and_then(|d| Dev::parse(d)).ok_or(Fail::Bad)?;
        let fmt = t.get(2).and_then(|f| Fmt::parse(f)).ok_or(Fail::Bad)?;
        let (w, h) = (n(op, 3)?, n(op, 4)?);
        let depth = match t.get(5) {
            None => None,
            Some(z) => Some(Depth::parse(z).ok_or(Fail::Bad)?),
        };
        if !(1..=256).contains(&w) || !(1..=256).contains(&h) || t.len() > 6 {
            return Err(Fail::Bad);
        }
        let Some(ver) = self.ver else {
            out.push("nodev".into());
            return Ok(true);
        };
        self.release()?;
        self.dev = None;
        self.rs.clear();
        hit(clause::D3D7_DEVICE);
        let hw = match dev {
            Dev::Hal | Dev::Tnl => true,
            Dev::Rgb | Dev::Ref | Dev::Mmx | Dev::Ramp | Dev::Null => false,
        };
        // MEASURED (d3d7dev color-*, dev8-*): the display's video memory has no 24-bit or 8-bit
        // render targets
        if hw && matches!(fmt, Fmt::R24 | Fmt::P8) {
            hit(clause::D3D7_DEVICE_HW24);
            out.push(format!("d3ddev surface hr {DDERR_UNSUPPORTED:08x}"));
            return Ok(true);
        }
        // MEASURED (dev golden: 7 devices x 4 versions x 9 targets): a 24-bit z-buffer in system
        // memory has no pixel format, none in the display's video memory takes 24 or 32 bits
        match (depth, hw) {
            (Some(Depth::Z24), false) => {
                out.push(format!("d3ddev z hr {DDERR_INVALIDPIXELFORMAT:08x}"));
                return Ok(true);
            }
            (Some(Depth::Z24 | Depth::Z32), true) => {
                out.push(format!("d3ddev z hr {DDERR_UNSUPPORTED:08x}"));
                return Ok(true);
            }
            (None | Some(Depth::Z16), true) | (None | Some(Depth::Z16 | Depth::Z32), false) => {}
        }
        // MEASURED: which device each version makes: RGB, MMX and the HAL everywhere, T&L HAL
        // only 7, ramp only 1 and 2 (3: E_INVALIDARG, 7: unknown); no reference or null device;
        // 8 bpp targets want a palette
        let made = match (dev, ver) {
            (Dev::Ref | Dev::Null, _) | (Dev::Ramp, Ver::V7) => Err(E_NOINTERFACE),
            (Dev::Ramp, Ver::V3) | (Dev::Tnl, Ver::V1 | Ver::V2 | Ver::V3) => Err(E_INVALIDARG),
            (Dev::Rgb | Dev::Hal | Dev::Tnl | Dev::Mmx | Dev::Ramp, _) if fmt == Fmt::P8 => Err(DDERR_NOPALETTEATTACHED),
            (Dev::Rgb, _) => Ok(Family::Soft { mmx: false }),
            (Dev::Mmx, _) => Ok(Family::Soft { mmx: true }),
            (Dev::Hal, _) => Ok(Family::Hw { tnl: false }),
            (Dev::Tnl, Ver::V7) => Ok(Family::Hw { tnl: true }),
            (Dev::Ramp, Ver::V1 | Ver::V2) => Ok(Family::Ramp),
        };
        let family = match made {
            Ok(f) => f,
            Err(hr) => {
                out.push(format!("d3ddev hr {hr:08x}"));
                return Ok(true);
            }
        };
        let k = usize::try_from(w * h).map_err(|_| Fail::Bad)?;
        // MEASURED (v1 golden): a new target holds zeros
        let rows = usize::try_from(h).ok().ok_or(Fail::Bad)?;
        let rt = Target {
            w,
            h,
            fmt,
            px: vec![0; k],
            color_pad: vec![[0; 2]; if fmt == Fmt::R24 { rows } else { 0 }],
            depth,
            z: vec![0; if depth.is_some() { k } else { 0 }],
            z_pad: vec![[0; 3]; if depth.is_some() { rows } else { 0 }],
        };
        self.dev = Some(Device { heap: Heap::Intact, family, ver, spans: crate::model::ramp::Spans::default(), rt, viewport: None });
        if depth.is_some() {
            // MEASURED: ZENABLE is on when the target had a z-buffer
            self.rs.insert(Rs::ZEnable.id(), 1);
        }
        out.push("d3ddev ok".into());
        Ok(true)
    }

    fn draw(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        let t = op.tok.as_slice();
        let ver = match (self.ver, &self.dev) {
            (Some(Ver::V1), _) | (None, _) | (_, None) => None,
            (Some(Ver::V2), Some(_)) => Some(DrawVer::V2),
            (Some(Ver::V3), Some(_)) => Some(DrawVer::V3),
            (Some(Ver::V7), Some(_)) => Some(DrawVer::V7),
        };
        match t[0].as_str() {
            "d3dviewport" => {
                let (x, y, w, h) = (vertex_coord(op, 1)?, vertex_coord(op, 2)?, vertex_coord(op, 3)?, vertex_coord(op, 4)?);
                if t.len() != 5 || x < 0 || y < 0 || w < 1 || h < 1 {
                    return Err(Fail::Bad);
                }
                let (Some(DrawVer::V7), Some(dev)) = (ver, self.dev.as_mut()) else {
                    out.push("nodev".into());
                    return Ok(true);
                };
                let r = x.checked_add(w).ok_or(Fail::Bad)?;
                let b = y.checked_add(h).ok_or(Fail::Bad)?;
                if r > dev.rt.w || b > dev.rt.h {
                    return Err(Fail::Bad);
                }
                let inset = x != 0 || y != 0 || r != dev.rt.w || b != dev.rt.h;
                dev.viewport = inset.then_some(Clip { l: x, t: y, r, b });
                hit(clause::D3D7_VIEWPORT);
                out.push("d3dviewport ok".into());
            }
            "d3drs" => {
                let set = match t.get(1).map(String::as_str) {
                    Some("set") => true,
                    Some("get") => false,
                    _ => return Err(Fail::Bad),
                };
                let st = n(op, 2)?;
                let v = if set { n32(op, 3)? } else { 0 };
                if t.len() != if set { 4 } else { 3 } {
                    return Err(Fail::Bad);
                }
                let Some(ver) = ver else {
                    out.push("nodev".into());
                    return Ok(true);
                };
                hit(clause::D3D7_RS);
                if set {
                    // MEASURED (rsset golden): SetRenderState keeps any value of a known state
                    // for GetRenderState; an unknown state: E_INVALIDARG
                    if rs_default(ver.into(), st).is_none() {
                        out.push(format!("rs set {st} hr {E_INVALIDARG:08x}"));
                    } else {
                        hit(clause::D3D7_STATES);
                        self.rs.insert(st, v);
                    }
                } else {
                    match self.state(st) {
                        Some(v) => out.push(format!("rs {st} = {v:08x}")),
                        None => out.push(format!("rs {st} hr {E_INVALIDARG:08x}")),
                    }
                }
            }
            "d3dclear" => {
                let c = n32(op, 1)?;
                let mut i = 2;
                let mut z = None;
                if t.get(i).is_some_and(|v| v == "z") {
                    z = Some(n(op, i + 1)? as f32 / 1000.0);
                    i += 2;
                }
                let r = if t.len() == i + 4 {
                    Some((n(op, i)?, n(op, i + 1)?, n(op, i + 2)?, n(op, i + 3)?))
                } else if t.len() == i {
                    None
                } else {
                    return Err(Fail::Bad);
                };
                let (Some(ver), Some(d)) = (ver, self.dev.as_mut()) else {
                    out.push("nodev".into());
                    return Ok(true);
                };
                clear(ver, d, c, z, r, out)?;
            }
            "d3dline" => {
                // a line list of one line, one colour or one an end (c0/c1)
                let [c, c1] = line_colors(t.get(1).ok_or(Fail::Bad)?)?;
                let mut v = [(0i64, 0i64); 2];
                for (k, p) in v.iter_mut().enumerate() {
                    *p = (vertex_coord(op, 2 + 2 * k)?, vertex_coord(op, 3 + 2 * k)?);
                }
                if t.len() != 6 {
                    return Err(Fail::Bad);
                }
                if ver.is_none() || self.dev.is_none() {
                    out.push("nodev".into());
                    return Ok(true);
                }
                let st = States::read(self)?;
                let d = self.dev.as_mut().ok_or(Fail::Bad)?;
                let tri = Tri { v: [v[0], v[1], v[1]], c: [c, c1, c1], spec: [0; 3], z: 0.5, nudge: 0.0 };
                let col = |x: u32| bgra(if st.flat { c } else { x });
                let clip = d.viewport.unwrap_or(Clip { l: 0, t: 0, r: d.rt.w, b: d.rt.h });
                let writes = match d.family {
                    Family::Ramp => {
                        let fmt = d.rt.fmt;
                        ramp_writes(&mut d.spans, &mut d.heap, &st, &tri, Prim::Line, d.rt.w, d.rt.h, fmt)?
                    }
                    Family::Soft { .. } if outside_clip(v, clip) => {
                        hit(clause::D3D7_LINE);
                        Vec::new()
                    },
                    // MEASURED (d3d7dev farcolour-7-*, farline-7-*): d3dim700's front end cuts a
                    // line with an end past the guard band at the band (clean-room notes D.1)
                    Family::Soft { .. } if d.ver == Ver::V7 && !in_guard(&v) => {
                        let axial = v[0].0 == v[1].0 || v[0].1 == v[1].1;
                        let a = col(c);
                        let b = col(c1);
                        let one_end_inside = v.into_iter().any(in_guard_band);
                        let plain_color = st.blend.is_none() && st.alphatest.is_none();
                        let phase_states = plain_color && !st.specular
                            && st.fog.is_none() && d.rt.depth.is_none();
                        // The software render target stores RGB. With alpha testing and
                        // blending disabled, varying diffuse alpha does not change coverage or color.
                        let [ab, ag, ar, _] = a;
                        let [bb, bg, br, _] = b;
                        let same_rgb = [ab, ag, ar] == [bb, bg, br];
                        let same_visible_color = phase_states && same_rgb;
                        let extent = v.into_iter().map(|(x, y)| x.unsigned_abs().max(y.unsigned_abs())).max().unwrap_or_default();
                        let projected = phase_states && (st.lastpixel || same_rgb)
                            && (extent <= 1 << 20 || axial && extent <= 1 << 24)
                            || axial && guard_exit_rounds_to_start(v, clip)?;
                        let measured_phase = projected || if axial {
                            a == b || same_visible_color || one_end_inside
                        } else {
                            (plain_color && a == b || same_visible_color) && guard_diagonal_phase(v)
                                || same_visible_color && extent <= 1 << 22 && integral_guard_crossings(v)
                        };
                        let cut = if projected { GuardCut::Line(clip) } else { GuardCut::Screen };
                        let clipped = cut_guard([(v[0], a), (v[1], b)], cut)?;
                        if d.viewport.is_some() && !measured_phase {
                            super::approx(open::D3D7_TRI_CLIP)?;
                        }
                        match clipped {
                            Some((e, cs)) => soft_line(&st, e, cs, d.rt.w, d.rt.h)?,
                            None => Vec::new(),
                        }
                    },
                    // (two colours: each end its own, the walk's or the planes' (D3D7.GOURAUD);
                    // d3dim.dll's lines past the guard band too: the walk whole, MEASURED d3d7dev
                    // farcolour-2-*, -3-*)
                    Family::Soft { .. } | Family::Hw { .. } if c != c1 => line_writes(d.family, &st, [(v[0], col(c), [0; 4]), (v[1], col(c1), [0; 4])], d.rt.w, d.rt.h)?,
                    Family::Soft { .. } | Family::Hw { .. } => cover_writes(&line(d.family, v, st.lastpixel, d.rt.w, d.rt.h)?, d.rt.w),
                };
                paint(d, &st, &tri, &writes)?;
            }
            // (the case's x and y in 64ths are, on an 8 x 8 target under the identity transforms,
            // whole 16ths of a pixel: the triangle is the screen space one, each vertex with the
            // front end's fog factor as its specular alpha)
            "d3dxyz" => {
                let c = n32(op, 1)?;
                if t.len() != 11 {
                    return Err(Fail::Bad);
                }
                if ver.is_none_or(|v| v != DrawVer::V7) {
                    out.push("nodev".into());
                    return Ok(true);
                }
                let st = States::read(self)?;
                let mode = self.rs(Rs::FogVertexMode);
                let [start, end, density] = [Rs::FogStart, Rs::FogEnd, Rs::FogDensity].map(|s| f32::from_bits(self.rs(s)));
                let d = self.dev.as_mut().ok_or(Fail::Bad)?;
                if (d.rt.w, d.rt.h) != (8, 8) {
                    return Err(Fail::Bad);
                }
                let mut v = [(0i64, 0i64); 3];
                let mut spec = [0u32; 3];
                for ([xi, yi, zi], (p, s)) in [[2, 3, 4], [5, 6, 7], [8, 9, 10]].into_iter().zip(v.iter_mut().zip(&mut spec)) {
                    let x = vertex_coord(op, xi)?.checked_add(64).ok_or(Fail::Bad)?;
                    let y = 64i64.checked_sub(vertex_coord(op, yi)?).ok_or(Fail::Bad)?;
                    *p = (x, y);
                    let z = f32::from(i16::try_from(n(op, zi)?).ok().ok_or(Fail::Bad)?) / 1000.0;
                    if !(0.0..=1.0).contains(&z) {
                        return Err(Fail::Bad);
                    }
                    hit(clause::D3D7_VFOG);
                    *s = u32::from(vertex_fog(mode, [start, end, density], z)?) << 24;
                }
                // (MEASURED d3d7shade vfog-*: the RGB and MMX devices; no other is asked)
                if !matches!(d.family, Family::Soft { .. }) || st.fill != Fill::Solid {
                    return Err(Fail::Bad);
                }
                // (the front end's vertices at depth 0 and 1 are drawn; no z-buffer is asked)
                if d.rt.depth.is_some() {
                    return Err(Fail::Bad);
                }
                draw_tri(d, &st, &Tri { v, c: [c; 3], spec, z: 0.5, nudge: XYZ_NUDGE })?;
            }
            "d3dtri" => {
                let c = colors(t.get(1).ok_or(Fail::Bad)?)?;
                let mut v = [(0i64, 0i64); 3];
                for (k, p) in v.iter_mut().enumerate() {
                    *p = (vertex_coord(op, 2 + 2 * k)?, vertex_coord(op, 3 + 2 * k)?);
                }
                let mut z = 0.5f32;
                let mut spec = [0u32; 3];
                let mut k = 8;
                while k < t.len() {
                    match (t[k].as_str(), t.get(k + 1)) {
                        ("z", Some(_)) => z = n(op, k + 1)? as f32 / 1000.0,
                        ("spec", Some(sp)) => spec = colors(sp)?,
                        _ => return Err(Fail::Bad),
                    }
                    k += 2;
                }
                if ver.is_none() {
                    out.push("nodev".into());
                    return Ok(true);
                }
                let st = States::read(self)?;
                let d = self.dev.as_mut().ok_or(Fail::Bad)?;
                draw_tri(d, &st, &Tri { v, c, spec, z, nudge: 0.0 })?;
            }
            "d3dfill" | "d3ddump" | "d3dzdump" => {
                let seed = if t[0] == "d3dfill" { Some(n32(op, 1)?) } else { None };
                if t.len() != if seed.is_some() { 2 } else { 1 } {
                    return Err(Fail::Bad);
                }
                let Some(d) = self.dev.as_mut() else {
                    out.push("nodev".into());
                    return Ok(true);
                };
                let rt = &mut d.rt;
                let zdump = t[0] == "d3dzdump";
                let b = match (zdump, rt.depth) {
                    (true, None) => {
                        out.push("nodev".into());
                        return Ok(true);
                    }
                    (true, Some(dp)) => dp.bytes(),
                    (false, _) => rt.fmt.bytes(),
                };
                hit(clause::D3D7_LOCK);
                if let Some(seed) = seed {
                    let mut g = crate::rng::XorShift32::new(seed);
                    for p in rt.px.iter_mut() {
                        let mut v = 0;
                        for k in 0..b {
                            v |= (g.next() & 0xff) << (8 * k);
                        }
                        *p = v;
                    }
                    return Ok(true);
                }
                let data = if zdump { &rt.z } else { &rt.px };
                out.push(format!("dd {} {} {} {}", if zdump { "z" } else { "rt" }, rt.w, rt.h, b * 8));
                for row in data.chunks(usize::try_from(rt.w).map_err(|_| Fail::Bad)?) {
                    out.push(row.iter().map(|v| v.to_le_bytes()[..b].iter().map(|x| format!("{x:02x}")).collect::<String>()).collect());
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// the fog factor (255: the vertex's own colour) FOGVERTEXMODE gives a vertex at view depth z:
/// D3DFOG_EXP (1), D3DFOG_EXP2 (2) or D3DFOG_LINEAR (3), rounded to the nearest of 255 steps with
/// ties to even; linear compares with the start first, so a start past the end holds too
pub fn vertex_fog(mode: u32, [start, end, density]: [f32; 3], z: f32) -> Res<u8> {
    let part = match mode {
        1 => (-density * z).exp(),
        2 => (-(density * z) * (density * z)).exp(),
        3 if z < start => 1.0,
        3 if z > end => 0.0,
        3 => (end - z) / (end - start),
        _ => return Err(Fail::Bad),
    };
    let factor = (part * 255.0).round_ties_even().clamp(0.0, 255.0);
    // (no step compares with NaN, which linear fog gives at start = z = end: 0)
    Ok((0..=u8::MAX).find(|&k| f32::from(k) >= factor).unwrap_or_default())
}

/// Clear of the target (and z-buffer) in rectangle r (None: all)
fn clear(ver: DrawVer, d: &mut Device, c: u32, z: Option<f32>, r: Option<(i64, i64, i64, i64)>, out: &mut Vec<String>) -> Res<()> {
    let rt = &mut d.rt;
    let zv = match (z, rt.depth) {
        (Some(_), None) => {
            // MEASURED (d3d7dev clearnoz-*: whole and in a rectangle, every software drawer):
            // D3DCLEAR_ZBUFFER without a z-buffer fails and clears nothing in versions 3 and 7;
            // IDirect3DViewport2::Clear clears the target alone
            hit(clause::D3D7_CLEAR_NOZ);
            match ver {
                DrawVer::V3 | DrawVer::V7 => {
                    out.push(format!("clear hr {D3DERR_ZBUFFER_NOTPRESENT:08x}"));
                    return Ok(());
                }
                DrawVer::V2 => None,
            }
        }
        (None, _) => None,
        // MEASURED (d3d7dev zrange): IDirect3DViewport2::Clear takes no z, it clears to the
        // largest value
        (Some(_), Some(dp)) if ver == DrawVer::V2 => {
            hit(clause::D3D7_CLEAR_Z2);
            Some(dp.max())
        }
        (Some(z), Some(dp)) => {
            hit(clause::D3D7_CLEAR_Z);
            Some(clear_z(dp, z))
        }
    };
    // MEASURED (clearrects golden): the rectangle clipped to the target; one turned round or
    // empty clears nothing
    hit(clause::D3D7_CLEAR);
    // MEASURED (d3d7dev color-*): software targets truncate and drop alpha; the HAL rounds, and
    // keeps the alpha bits Clear's color has (32 bits: 8, 555: the top one); ramp clears to 0
    let v = match d.family {
        Family::Soft { .. } => pixel(rt.fmt, c),
        Family::Hw { .. } => {
            hit(clause::D3D7_HW_COLOR);
            clear_pixel_hw(rt.fmt, c)
        }
        Family::Ramp => {
            hit(clause::D3D7_RAMP);
            0
        }
    };
    let full = Clip { l: 0, t: 0, r: rt.w, b: rt.h };
    let rect = r.map_or(full, |(l, t, r, b)| Clip { l, t, r, b });
    let clipped = d.viewport.unwrap_or(full).intersect(rect);
    for y in clipped.t..clipped.b {
        for x in clipped.l..clipped.r {
            let k = usize::try_from(y * rt.w + x).map_err(|_| Fail::Bad)?;
            rt.px[k] = v;
            if let Some(zv) = zv {
                rt.z[k] = zv;
            }
        }
    }
    Ok(())
}

/// how a triangle's z is written: by the software rasterizers over each pixel's old z, by the
/// HAL as one value
#[derive(Clone, Copy)]
enum Zw {
    Soft(Depth),
    Hw(u32),
}

/// one D3DTLVERTEX triangle: x, y in 16ths of a pixel, diffuse and specular ARGB, z
struct Tri {
    v: [(i64, i64); 3],
    c: [u32; 3],
    spec: [u32; 3],
    z: f32,
    /// what the front end adds to a D3DFVF_XYZ vertex's screen x and y (0 for a TL vertex)
    nudge: f32,
}

/// the render states a triangle is drawn with, parsed
struct States {
    cull: Cull,
    fill: Fill,
    flat: bool,
    dither: bool,
    zenable: bool,
    zwrite: bool,
    zfunc: Cmp,
    alphatest: Option<(Cmp, u32)>,
    blend: Option<(Factor, Factor)>,
    fog: Option<u32>,
    specular: bool,
    lastpixel: bool,
}

/// the drawers measured with states past their enumeration
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Seen {
    /// the RGB and MMX rasterizers and the ramp device, every version
    Soft,
    /// the HAL and the T&L HAL
    Hal,
}

/// the effective cull mode, including the measured fallback past D3DCULL
pub fn cull_state(v: u32, hal: bool) -> Cull {
    match v {
        1 => Cull::None,
        2 => Cull::Cw,
        3 => Cull::Ccw,
        _ if hal => Cull::Ccw,
        _ => Cull::None,
    }
}

/// the effective fill mode, with values past D3DFILL solid
pub fn fill_state(v: u32) -> Fill {
    match v {
        1 => Fill::Point,
        2 => Fill::Wireframe,
        _ => Fill::Solid,
    }
}

/// whether the shade mode is flat, with values past D3DSHADE Gouraud
pub fn shade_state_flat(v: u32) -> bool {
    v == 1
}

/// the effective z compare, including the HAL's modulo-8 fallback
pub fn zfunc_state(v: u32, hal: bool) -> Option<Cmp> {
    Cmp::parse(v).or_else(|| if hal { Cmp::parse((v.wrapping_sub(1) & 7).wrapping_add(1)) } else { Some(Cmp::LessEqual) })
}

/// the effective alpha test, or the HAL crash measured for a bad function
pub fn alpha_state(enabled: bool, func: u32, reference: u32, hal: bool) -> Res<Option<(Cmp, u32)>> {
    if !enabled {
        return Ok(None);
    }
    match (Cmp::parse(func), hal) {
        (Some(f), _) => Ok(Some((f, reference & 255))),
        (None, false) => Ok(None),
        (None, true) => Err(Fail::Crash),
    }
}

/// the effective blend factor, or the HAL crash measured outside its Direct3D 9 range
pub fn blend_factor_state(v: u32, hal: bool, default: Factor) -> Res<Factor> {
    match (Factor::parse(v), hal, v) {
        (Some(f), _, _) => Ok(f),
        (None, false, _) => Ok(default),
        (None, true, 14 | 17) => Ok(Factor::One),
        (None, true, 15 | 16) => Ok(Factor::Zero),
        (None, true, _) => Err(Fail::Crash),
    }
}

impl States {
    fn read(d: &D3d7) -> Res<States> {
        let st = |s: Rs| d.rs(s);
        // the drawers whose answer to a state past its enumeration is measured (d3d7dev
        // badstate-*, d3d7bad*)
        let seen = match d.dev.as_ref().map(|x| x.family) {
            Some(Family::Soft { .. } | Family::Ramp) => Seen::Soft,
            Some(Family::Hw { .. }) => Seen::Hal,
            // (states are read only for a draw, which needs a device)
            None => return Err(Fail::Bad),
        };
        // a state past its enumeration, D3D7.STATES.OTHER
        let past = || hit(clause::D3D7_STATES_OTHER);
        // MEASURED (badstate-*-cull0, -cull4, every drawer): a cull mode past D3DCULL is no
        // culling on the software rasterizers and the ramp device, CCW on the HAL and T&L HAL
        let raw_cull = st(Rs::CullMode);
        let cull = cull_state(raw_cull, seen == Seen::Hal);
        if !(1..=3).contains(&raw_cull) { past(); }
        // MEASURED (badstate-*-fill0, -fill4): solid
        let raw_fill = st(Rs::FillMode);
        let fill = fill_state(raw_fill);
        if !(1..=3).contains(&raw_fill) { past(); }
        // MEASURED (badstate-*-shade0, -shade3, -shade4): Gouraud, D3DSHADE_PHONG too
        let raw_shade = st(Rs::ShadeMode);
        let flat = shade_state_flat(raw_shade);
        if !(1..=2).contains(&raw_shade) { past(); }
        // MEASURED (badstate-*-zfunc0, -zfunc9, d3d7bad23, 24, 38, 39): a z function past D3DCMP
        // is the default LESSEQUAL on the software rasterizers and the ramp device; the HAL's
        // (a Direct3D 9 driver interface) wraps modulo 8, ((v − 1) mod 8) + 1: 0 ALWAYS, 9
        // NEVER, 10 LESS, 13 GREATER, 2^32 − 1 GREATEREQUAL (d3d7bad40..45)
        let raw_zfunc = st(Rs::ZFunc);
        let zfunc = zfunc_state(raw_zfunc, seen == Seen::Hal).ok_or(Fail::Bad)?;
        if Cmp::parse(raw_zfunc).is_none() { past(); }
        let raw_afunc = st(Rs::AlphaFunc);
        let alphatest = alpha_state(st(Rs::AlphaTestEnable) != 0, raw_afunc, st(Rs::AlphaRef), seen == Seen::Hal)?;
        if st(Rs::AlphaTestEnable) != 0 && Cmp::parse(raw_afunc).is_none() { past(); }
        let blend = match st(Rs::AlphaBlendEnable) {
            0 => None,
            _ => {
                // MEASURED (badstate-*-src0, -src14, -dst14, every drawer): the software
                // rasterizers and the ramp device take a factor past D3DBLEND as the default,
                // ONE for the source and ZERO for the destination; the HAL (a Direct3D 9 driver
                // interface) takes Direct3D 9's factors: 14 BLENDFACTOR and 15 INVBLENDFACTOR of the
                // default white (ONE, ZERO), 16 SRCCOLOR2 and 17 INVSRCCOLOR2 of no second colour
                // (ZERO, ONE), and its executor dies drawing with a factor 0 or past 17
                // (d3d7bad2, 7, 12..22, 27..37)
                let f = |s: Rs, dflt: Factor| {
                    let raw = st(s);
                    if Factor::parse(raw).is_none() { past(); }
                    blend_factor_state(raw, seen == Seen::Hal, dflt)
                };
                Some((f(Rs::SrcBlend, Factor::One)?, f(Rs::DestBlend, Factor::Zero)?))
            }
        };
        Ok(States {
            cull,
            fill,
            flat,
            dither: st(Rs::DitherEnable) != 0,
            zenable: st(Rs::ZEnable) != 0,
            zwrite: st(Rs::ZWriteEnable) != 0,
            zfunc,
            alphatest,
            blend,
            fog: (st(Rs::FogEnable) != 0).then(|| st(Rs::FogColor)),
            specular: st(Rs::SpecularEnable) != 0,
            lastpixel: st(Rs::LastPixel) != 0,
        })
    }
}

/// which pixels a triangle covers
pub fn coverage(family: Family, v: [(i64, i64); 3], w: i64, h: i64) -> Res<Vec<bool>> {
    let area = (v[1].0 - v[0].0) * (v[2].1 - v[0].1) - (v[2].0 - v[0].0) * (v[1].1 - v[0].1);
    let (a, b, c) = if area > 0 { (v[0], v[1], v[2]) } else { (v[0], v[2], v[1]) };
    let edges = [(a, b), (b, c), (c, a)];
    let mut cover = Vec::with_capacity(usize::try_from(w * h).map_err(|_| Fail::Bad)?);
    for py in 0..h {
        for px in 0..w {
            let (sx, sy) = (px * 16, py * 16);
            let mut ins = true;
            for &((ax, ay), (bx, by)) in &edges {
                let (dx, dy) = (bx - ax, by - ay);
                let e = dx * (sy - ay) - dy * (sx - ax);
                match family {
                    // MEASURED (d3d7rast dev-*: 44 of 44 dumps, clipped ones too): the top-left
                    // rule at integer sample points (y down, the edges clockwise on screen; a
                    // pixel on an edge is drawn when the edge runs up the screen or is flat with
                    // the inside below)
                    Family::Hw { .. } => {
                        let topleft = dy < 0 || (dy == 0 && dx > 0);
                        if e < 0 || (e == 0 && !topleft) {
                            ins = false;
                        }
                    }
                    // (the exact inside, for a triangle crossing the target; one inside is
                    // walked)
                    Family::Soft { .. } | Family::Ramp => {
                        if e < 0 {
                            ins = false;
                        }
                    }
                }
            }
            cover.push(ins);
        }
    }
    match family {
        Family::Hw { .. } => {
            hit(clause::D3D7_TRI_HW);
            Ok(cover)
        }
        // (the software rasterizers: soft_writes)
        Family::Soft { .. } | Family::Ramp => Err(Fail::Bad),
    }
}


/// a finite f32 times 2^64, when that is a whole number that fits
fn f32_scaled(v: f32) -> Option<i128> {
    let bits = v.to_bits();
    let exp = i32::try_from(bits >> 23 & 0xff).ok()?;
    let man = i128::from(bits & 0x7f_ffff);
    if exp == 0 && man == 0 {
        return Some(0);
    }
    if exp == 0 || exp == 255 {
        return None;
    }
    let m = (man | 1 << 23) * if bits >> 31 == 1 { -1 } else { 1 };
    // (v = m · 2^(exp − 150))
    let sh = exp - 150 + 64;
    match u32::try_from(sh) {
        Ok(up) if up <= 96 => Some(m << up),
        Ok(_) => None,
        Err(_) => {
            let down = u32::try_from(-sh).ok().filter(|d| *d < 120)?;
            (m & ((1i128 << down) - 1) == 0).then(|| m >> down)
        }
    }
}

/// a 16ths coordinate in f32 pixels (exact)
fn px_f32(c: i64) -> Option<f32> {
    i16::try_from(c).ok().map(|c| f32::from(c) / 16.0)
}

/// how an edge's f32 slope (bottom x − top x) / (bottom y − top y) is rounded
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlopeRound {
    /// to nearest (the short edges)
    Nearest,
    /// toward zero (the long edge, top to bottom vertex)
    TowardZero,
}

/// an edge's f32 walk from its row `first`: (its x there, its slope), each times 2^64. The slope
/// (bottom x − top x) / (bottom y − top y) of the vertices in f32 pixels, rounded by `round`; the
/// x top x + (first − top y) · slope, each step rounded to nearest; None where a vertex or the
/// arithmetic leaves f32 or i128
fn f32_edge(t: (i64, i64), b: (i64, i64), first: i64, round: SlopeRound) -> Option<(i128, i128)> {
    let (tx, ty, bx, by) = (px_f32(t.0)?, px_f32(t.1)?, px_f32(b.0)?, px_f32(b.1)?);
    let nearest = (bx - tx) / (by - ty);
    let slope = match round {
        SlopeRound::Nearest => nearest,
        SlopeRound::TowardZero => {
            // (one f32 step toward zero, the magnitude's bits less one, when rounding to nearest
            // went past the exact slope 16 dx / 16 dy, dy > 0)
            let past = f32_scaled(nearest)?.checked_mul(i128::from(b.1 - t.1))?.checked_sub(i128::from(b.0 - t.0).checked_mul(1i128 << 64)?)?;
            if nearest != 0.0 && past != 0 && (past > 0) == (nearest > 0.0) { f32::from_bits(nearest.to_bits() - 1) } else { nearest }
        }
    };
    let x0 = tx + (f32::from(i16::try_from(first).ok()?) - ty) * slope;
    Some((f32_scaled(x0)?, f32_scaled(slope)?))
}

/// whether the f32 walk of edge t..b (f32_edge) lies past the pixel on the k-th row after its
/// first row `first`, where the exact x is a whole pixel; None where the arithmetic leaves i128
pub fn f32_past(t: (i64, i64), b: (i64, i64), first: i64, k: i64, round: SlopeRound) -> Option<bool> {
    let (x0, slope) = f32_edge(t, b, first, round)?;
    let (dxn, dyn_) = (i128::from(b.0 - t.0), i128::from(b.1 - t.1));
    let den = 16 * dyn_;
    let num = i128::from(t.0) * dyn_ + i128::from(first * 16 - t.1) * dxn;
    let one = 1i128 << 64;
    // ((x0 − num / den) + k (slope − 16 dxn / den)) · den · 2^64
    let e0 = x0.checked_mul(den)?.checked_sub(num.checked_mul(one)?)?;
    let ed = slope.checked_mul(den)?.checked_sub((16 * dxn).checked_mul(one)?)?;
    Some(e0.checked_add(ed.checked_mul(i128::from(k))?)? > 0)
}

/// the pixels of a line from v[0] to v[1] (1/16 pixel units): MEASURED (d3d7dev lines-*,
/// lineties-*, linemoves-*, lineseq-*: 2552 of 2552 soft lines, 820 of 820 ties) on the software
/// rasterizers and the ramp device, the line crosses each whole column m of its major axis (x when
/// |dx| >= |dy|) strictly between its ends at the floor of its f32 walk there (about v + 7/16, v
/// the exact line); an end on a whole column takes that rule too, another one its diamond: the
/// pixel of centre (ceil(x - 1/2), ceil(y - 1/2)) when |x - cx| + |y - cy| < 1/2, or on the
/// diamond's corner; the start's pixel is drawn, the last one's drawn with LASTPIXEL and taken out
/// without. A corner at the last end of a line within 1/4 pixel of the diagonal, ends outside the
/// target are clipped there (D3D7.LINE, outlines-*), and past the guard band the target holds the
/// walk of the whole line (farline-*); the HAL's: crate::model::warp (D3D7.LINE.HW)
pub fn line(family: Family, v: [(i64, i64); 2], lastpixel: bool, w: i64, h: i64) -> Res<Vec<bool>> {
    // (MEASURED, d3d7dev farline-*: a soft line with an end past the guard band −4096..4095,
    // which the front end clips there (clean-room notes D.1), has in the target the pixels of
    // its walk whole; the ramp device's lines go through crate::model::ramp)
    match family {
        Family::Ramp => return Err(Fail::Bad),
        Family::Soft { .. } => {}
        Family::Hw { .. } => {
            hit(clause::D3D7_LINE_HW);
            return crate::model::warp::line(v, w, h);
        }
    }
    let mut cover = vec![false; usize::try_from(w * h).map_err(|_| Fail::Bad)?];
    hit(clause::D3D7_LINE);
    for (x, y) in crate::model::d3dim::line(v.map(|(x, y)| (snap16(x), snap16(y))), lastpixel)? {
        if (0..w).contains(&x) && (0..h).contains(&y) {
            *cover.get_mut(usize::try_from(y * w + x).map_err(|_| Fail::Bad)?).ok_or(Fail::Bad)? = true;
        }
    }
    Ok(cover)
}

/// The software guard band in screen pixels.
const GB_LO: f32 = -4096.0;
const GB_HI: f32 = 4095.0;

#[derive(Clone, Copy)]
enum GuardCut {
    /// Clip in screen coordinates from the outside endpoint.
    Screen,
    /// ClipSingleLine interpolates from the first submitted endpoint.
    Line(Clip),
    /// Polygon clipping interpolates from the inside endpoint.
    Edge(Clip),
}

#[derive(Clone, Copy)]
struct GuardAxis {
    origin: f32,
    extent: f32,
}

impl GuardAxis {
    fn normalized(self, x: f32) -> f32 {
        (x - self.origin) * (1.0 / self.extent)
    }

    fn screen(self, x: f32) -> f32 {
        x * self.extent + self.origin
    }
}

#[derive(Clone, Copy)]
struct ClipEnd {
    x: f32,
    y: f32,
    c: [f32; 4],
    // A cut snaps onto its last plane only on the way back to screen coordinates.
    side: Option<(bool, f32)>,
}

/// The screen-space guard cut, also used for the long-coordinate domain.
pub fn guard_clip(ends: [((i64, i64), [u8; 4]); 2]) -> Res<Option<([(i64, i64); 2], [[u8; 4]; 2])>> {
    cut_guard(ends, GuardCut::Screen)
}

/// MEASURED tests/fixtures/d3d7_line_guard_phase.txt and tests/d3d7_line_viewport.py:
/// project TL vertices and guard planes through the same viewport reciprocal.
/// Subtract the two separately rounded distances to get the denominator.
/// At an exact half subpixel, computing the distance between the vertices
/// directly, or snapping the first cut before the second, changes coverage.
fn cut_guard(ends: [((i64, i64), [u8; 4]); 2], cut: GuardCut)
    -> Res<Option<([(i64, i64); 2], [[u8; 4]; 2])>>
{
    let (x, y) = match cut {
        GuardCut::Screen => (GuardAxis { origin: 0.0, extent: 1.0 }, GuardAxis { origin: 0.0, extent: 1.0 }),
        GuardCut::Line(v) | GuardCut::Edge(v) => {
            hit(clause::D3D7_TRI_CLIP);
            let exact = |n| i16::try_from(n).map(f32::from).ok().ok_or(Fail::Bad);
            (GuardAxis { origin: exact(v.l)?, extent: exact(v.r.wrapping_sub(v.l))? },
             GuardAxis { origin: exact(v.b)?, extent: exact(v.b.wrapping_sub(v.t))? })
        }
    };
    let end = |((u, v), c): ((i64, i64), [u8; 4])| -> Res<ClipEnd> {
        Ok(ClipEnd { x: x.normalized(px16(u)?), y: y.normalized(px16(v)?), c: c.map(f32::from), side: None })
    };
    let [ea, eb] = ends;
    let mut a = end(ea)?;
    let mut b = end(eb)?;
    for horizontal in [false, true] {
        let axis = if horizontal { y } else { x };
        for (bound, sign) in [(GB_LO, 1.0), (GB_HI, -1.0)] {
            let plane = axis.normalized(bound);
            let distance = |v: ClipEnd| ((if horizontal { v.y } else { v.x }) - plane) * sign;
            let (da, db) = (distance(a), distance(b));
            let first_out = da < 0.0;
            if first_out && db < 0.0 {
                return Ok(None);
            }
            if !first_out && db >= 0.0 {
                continue;
            }
            let from_first = match cut {
                GuardCut::Screen => first_out,
                GuardCut::Line(_) => true,
                GuardCut::Edge(_) => !first_out,
            };
            let (start, finish, t) = if from_first { (a, b, da / (da - db)) } else { (b, a, db / (db - da)) };
            let lerp = |p: f32, q: f32| (q - p) * t + p;
            let mut c = start.c;
            for (p, q) in c.iter_mut().zip(finish.c) {
                *p = lerp(*p, q).trunc();
            }
            let mut next = ClipEnd { x: lerp(start.x, finish.x), y: lerp(start.y, finish.y), c, side: Some((horizontal, bound)) };
            if matches!(cut, GuardCut::Screen) {
                if horizontal { next.y = bound; } else { next.x = bound; }
            }
            if first_out { a = next; } else { b = next; }
        }
    }
    let snap = |v: f32| crate::model::d3dim::trunc(v * 16.0 + 0.5).ok_or(Fail::Bad);
    let point = |p: ClipEnd, (u, v): (i64, i64)| -> Res<_> {
        match p.side {
            Some((true, side)) => Ok((snap(x.screen(p.x))?, snap(side)?)),
            Some((false, side)) => Ok((snap(side)?, snap(y.screen(p.y))?)),
            None => Ok((snap(px16(u)?)?, snap(px16(v)?)?)),
        }
    };
    let byte = |v: f32| crate::model::d3dim::trunc(v).and_then(|v| u8::try_from(v).ok()).ok_or(Fail::Bad);
    let bytes = |[r, g, b, a]: [f32; 4]| -> Res<_> { Ok([byte(r)?, byte(g)?, byte(b)?, byte(a)?]) };
    Ok(Some(([point(a, ea.0)?, point(b, eb.0)?], [bytes(a.c)?, bytes(b.c)?])))
}

/// The measured phase for solid 45-degree lines whose endpoints stay
/// within +/-2^22 in sixteenths.
fn guard_diagonal_phase([(ax, ay), (bx, by)]: [(i64, i64); 2]) -> bool {
    bx.abs_diff(ax) == by.abs_diff(ay)
        && [ax, ay, bx, by].into_iter().all(|v| v.unsigned_abs() <= 1 << 22)
}

/// MEASURED d3d7 line-interpolated-alpha-rgb-guard-blend-and-test:
/// on a power-of-two axis a long reversed line can lose the exit distance
/// to f32 rounding. The first cut then retains the exit color exactly.
fn guard_exit_rounds_to_start([(ax, ay), (bx, by)]: [(i64, i64); 2], viewport: Clip) -> Res<bool> {
    let (start, end, extent) = if ay == by {
        (ax, bx, viewport.r.abs_diff(viewport.l))
    } else {
        (ay, by, viewport.b.abs_diff(viewport.t))
    };
    if !extent.is_power_of_two() {
        return Ok(false);
    }
    let (start, end) = (px16(start)?, px16(end)?);
    let inside = start - GB_LO;
    let outside = end - GB_LO;
    Ok(start > GB_HI && end < GB_LO && (inside - outside).to_bits() == inside.to_bits())
}

/// Beyond the projected line domain keep the measured single-color family
/// with integral guard crossings, including exits through the minor axis.
/// Both coordinate magnitudes are bounded by 2^22 sixteenths here.
fn integral_guard_crossings([(ax, ay), (bx, by)]: [(i64, i64); 2]) -> bool {
    let lo = -65_536_i64;
    let hi = 65_520_i64;
    let mut crossed = false;
    for (a, b) in [((ax, ay), (bx, by)), ((ay, ax), (by, bx))] {
        let ((u, v), (end_u, end_v)) = if a.0 <= b.0 { (a, b) } else { (b, a) };
        if u >= hi || end_u <= lo {
            return false;
        }
        let run = end_u.wrapping_sub(u);
        let rise = end_v.wrapping_sub(v);
        let lower = lo.wrapping_mul(run);
        let upper = hi.wrapping_mul(run);
        for (plane, cut) in [(lo, u < lo), (hi, end_u > hi)] {
            if !cut {
                continue;
            }
            let crossing = v.wrapping_mul(run).wrapping_add(plane.wrapping_sub(u).wrapping_mul(rise));
            if (lower..=upper).contains(&crossing) {
                if crossing.rem_euclid(run) != 0 {
                    return false;
                }
                crossed = true;
            }
        }
    }
    crossed
}

/// Software lines and guarded wireframes wholly outside a viewport side are rejected before snapping.
fn outside_clip<const N: usize>(vertices: [(i64, i64); N], clip: Clip) -> bool {
    vertices.iter().all(|(x, _)| *x < clip.l.wrapping_mul(16))
        || vertices.iter().all(|(_, y)| *y < clip.t.wrapping_mul(16))
        || vertices.iter().all(|(x, _)| *x >= clip.r.wrapping_mul(16))
        || vertices.iter().all(|(_, y)| *y >= clip.b.wrapping_mul(16))
}

/// Whether a vertex in sixteenths lies in the software guard band −4096..4095.
fn in_guard_band((x, y): (i64, i64)) -> bool {
    let band = -4096 * 16..=4095 * 16;
    band.contains(&x) && band.contains(&y)
}

fn in_guard(v: &[(i64, i64)]) -> bool {
    v.iter().copied().all(in_guard_band)
}

/// the pixels a fan of WARP's (vertices in 256ths of a pixel, x + 1/2) covers: each triangle
/// (p0, pi, pi+1) by the top-left rule at the pixel centres (as coverage)
fn fan_coverage(p: &[(i128, i128)], w: i64, h: i64) -> Res<Vec<bool>> {
    let bad = || Fail::Bad;
    let n = usize::try_from(w.wrapping_mul(h)).ok().ok_or_else(bad)?;
    let wu = usize::try_from(w).ok().ok_or_else(bad)?.max(1);
    let mut cover = vec![false; n];
    let Some(&p0) = p.first() else { return Ok(cover) };
    let cross = |(ax, ay): (i128, i128), (bx, by): (i128, i128), (sx, sy): (i128, i128)| {
        let (dx, dy) = (bx.wrapping_sub(ax), by.wrapping_sub(ay));
        (dx, dy, dx.wrapping_mul(sy.wrapping_sub(ay)).wrapping_sub(dy.wrapping_mul(sx.wrapping_sub(ax))))
    };
    for pair in p.get(1..).unwrap_or(&[]).windows(2) {
        let &[p1, p2] = pair else { continue };
        let (_, _, area) = cross(p0, p1, p2);
        let (a, b, c) = match area.cmp(&0) {
            std::cmp::Ordering::Equal => continue,
            std::cmp::Ordering::Greater => (p0, p1, p2),
            std::cmp::Ordering::Less => (p0, p2, p1),
        };
        let edges = [(a, b), (b, c), (c, a)];
        for (k, o) in cover.iter_mut().enumerate() {
            let (px, py) = (k.checked_rem(wu).and_then(|v| i128::try_from(v).ok()).ok_or_else(bad)?, k.checked_div(wu).and_then(|v| i128::try_from(v).ok()).ok_or_else(bad)?);
            let centre = (px.wrapping_mul(256).wrapping_add(128), py.wrapping_mul(256).wrapping_add(128));
            let ins = edges.iter().all(|&(ea, eb)| {
                let (dx, dy, e) = cross(ea, eb, centre);
                let topleft = dy < 0 || (dy == 0 && dx > 0);
                e > 0 || (e == 0 && topleft)
            });
            if ins {
                *o = true;
            }
        }
    }
    Ok(cover)
}

/// the line setup's snap of a coordinate given in 16ths (x·16 exact): trunc_x87(x·16 + 1/2), toward
/// zero, so an end left of or above 0 moves one 16th toward it (clean-room notes D.1, outlines-*)
fn snap16(v: i64) -> i64 {
    if v < 0 { v.wrapping_add(1) } else { v }
}

/// the pixels of D3DFILL_POINT: MEASURED (d3d7dev fillmode-*-1-*: 48 x 2 random triangles,
/// LASTPIXEL on and off, every drawer) each vertex at its position rounded, x.5 up on the
/// software rasterizers and down on the HAL; the ramp device draws no points
fn points(family: Family, v: [(i64, i64); 3], w: i64, h: i64) -> Res<Vec<bool>> {
    hit(clause::D3D7_POINT);
    let mut cover = vec![false; usize::try_from(w * h).map_err(|_| Fail::Bad)?];
    let round = |c: i64| match family {
        Family::Soft { .. } | Family::Ramp => (c + 8).div_euclid(16),
        Family::Hw { .. } => (c + 7).div_euclid(16),
    };
    if family == Family::Ramp {
        return Ok(cover);
    }
    for (x, y) in v.map(|(x, y)| (round(x), round(y))) {
        if (0..w).contains(&x) && (0..h).contains(&y) {
            *cover.get_mut(usize::try_from(y * w + x).map_err(|_| Fail::Bad)?).ok_or(Fail::Bad)? = true;
        }
    }
    Ok(cover)
}

/// the bytes B, G, R, A of an ARGB colour
fn bgra(c: u32) -> [u8; 4] {
    c.to_le_bytes()
}

/// the colour of a point or line pixel from bytes B, G, R, A: the software span words (bytes
/// << 8, or as walked), the HAL's floats
fn words(c: [u16; 4]) -> Col {
    let [b, g, r, _] = c.map(|v| Fix88(u32::from(v)));
    Col::Words { rgb: [r, g, b], alpha: None }
}

/// the points of D3DFILL_POINT and their colours (clean-room notes D.3, D.4): MEASURED (d3d7dev
/// fillgouraud-*-1: three colours on every drawer) each vertex's own colour under Gouraud,
/// unchanged (the software span words its bytes << 8, the HAL's its bytes / 255), the first
/// vertex's when flat, and always on d3dim.dll's rasterizers (versions 1 to 3)
/// a point coordinate rounded as the drawer does
pub fn point_round(c: i64, hw: bool) -> i64 {
    c.wrapping_add(if hw { 7 } else { 8 }).div_euclid(16)
}

fn point_writes(family: Family, ver: Ver, st: &States, tri: &Tri, w: i64, h: i64) -> Res<Vec<Write>> {
    let flat = st.flat
        || match (family, ver) {
            (Family::Soft { .. }, Ver::V1 | Ver::V2 | Ver::V3) => true,
            (Family::Soft { .. }, Ver::V7) | (Family::Hw { .. } | Family::Ramp, _) => false,
        };
    let cover = points(family, tri.v, w, h)?;
    let round = |c: i64| point_round(c, matches!(family, Family::Hw { .. }));
    let [first, ..] = tri.c;
    let mut out = Vec::new();
    for (i, (&(x, y), &own)) in tri.v.iter().zip(&tri.c).enumerate() {
        let (px, py) = (round(x), round(y));
        let Some(k) = at(px, py, w, h)? else { continue };
        if !cover.get(k).copied().unwrap_or(false) {
            continue;
        }
        let c = bgra(if flat { first } else { own });
        let col = match family {
            Family::Soft { .. } | Family::Ramp => words(c.map(|b| u16::from(b) << 8)),
            Family::Hw { .. } => {
                let sp = bgra(*tri.spec.get(i).ok_or(Fail::Bad)?);
                let u = |b: u8| f32::from(b) / 255.0;
                let ([b, g, r, _], [sb, sg, sr, sa]) = (c.map(u), sp.map(u));
                let [_, _, _, alpha] = c;
                Col::Unit { rgb: hal_mix(st, [r, g, b], [sr, sg, sb], sa), alpha: Some(Alpha::Vertex(alpha)) }
            }
        };
        out.push(Write { k, x: px, y: py, c: col, offset: 0, fog: None });
    }
    Ok(out)
}

/// a HAL pixel's colour R, G, B past specular and fog, from its interpolated
/// diffuse d, specular s and fog factor f (the specular alpha): MEASURED (d3d7dev halspec-7-*:
/// points and edges of three colours, specular, then vertex fog) the specular added, the fog
/// factor held to 0..1 (a line's plane runs past its ends) and v·f + fog·(1 − f); whether the
/// sum is held to 1 before fog no case tells
fn hal_mix(st: &States, d: [f32; 3], s: [f32; 3], f: f32) -> [f32; 3] {
    let mut v = d;
    if st.specular {
        for (o, sv) in v.iter_mut().zip(s) {
            *o = (*o + sv).clamp(0.0, 1.0);
        }
    }
    if let Some(fc) = st.fog {
        let fcol = [16u32, 8, 0].map(|sh| f32::from(u8::try_from(fc >> sh & 255).unwrap_or(0)) / 255.0);
        let f = f.clamp(0.0, 1.0);
        for (o, c) in v.iter_mut().zip(fcol) {
            *o = *o * f + c * (1.0 - f);
        }
    }
    v
}

/// pixel (x, y)'s index in a w × h target, None off it
fn at(x: i64, y: i64, w: i64, h: i64) -> Res<Option<usize>> {
    if !(0..w).contains(&x) || !(0..h).contains(&y) {
        return Ok(None);
    }
    Ok(Some(usize::try_from(y.wrapping_mul(w).wrapping_add(x)).ok().ok_or(Fail::Bad)?))
}

/// the edges of D3DFILL_WIREFRAME and their colours (clean-room notes D.3, D.4): MEASURED (d3d7dev
/// fillgouraud-*-2: three colours on every drawer) each edge a line of its own two ends' colours,
/// later edges over earlier ones; the software rasterizers draw v0 v1, v1 v2, v2 v0, their
/// colours stepped in f32 along the major axis (crate::model::d3dim::LineWalk); the HAL the
/// same cycle from the vertex of the least x, each edge's plane its own (warp::LinePlane), a tie
/// in x not measured (D3D7.STATES.OTHER)
fn edge_writes(family: Family, ver: Ver, st: &States, tri: &Tri, w: i64, h: i64, mode: GuardCut) -> Res<Vec<Write>> {
    hit(clause::D3D7_WIREFRAME);
    // MEASURED (d3d7dev farwire-*): a vertex past the software guard band, d3dim700 cuts each
    // edge at the band as it cuts a line (guard_clip); d3dim.dll walks the whole edges
    let cut = ver == Ver::V7 && matches!(family, Family::Soft { .. }) && !in_guard(&tri.v);
    let [first, ..] = tri.c;
    // (vertex, its colour's bytes) in drawing order
    let ends: Vec<((i64, i64), [u8; 4], [u8; 4])> = tri.v.iter().zip(&tri.c).zip(&tri.spec).map(|((&p, &c), &sp)| (p, bgra(if st.flat { first } else { c }), bgra(sp))).collect();
    let start = match family {
        Family::Soft { .. } | Family::Ramp => 0,
        Family::Hw { .. } => {
            let least = tri.v.iter().map(|p| p.0).min().ok_or(Fail::Bad)?;
            let lows: Vec<usize> = tri.v.iter().enumerate().filter(|(_, p)| p.0 == least).map(|(i, _)| i).collect();
            let several = tri.c.iter().any(|&c| c != first);
            match lows.as_slice() {
                [i] => *i,
                _ if !several || st.flat => 0,
                // MEASURED (d3d7dev haltie-7-*, zeroarea-7-*-2): a tie goes to the vertex first
                // in call order (the one of least y fits as well)
                _ => *lows.first().ok_or(Fail::Bad)?,
            }
        }
    };
    let mut out = Vec::new();
    let cycle: Vec<_> = ends.iter().cycle().skip(start).take(4).collect();
    for pair in cycle.windows(2) {
        let &[&(pa, ca, sa), &(pb, cb, sb)] = pair else { return Err(Fail::Bad) };
        if cut {
            if let Some((e, cs)) = cut_guard([(pa, ca), (pb, cb)], mode)? {
                out.extend(soft_line(st, e, cs, w, h)?);
            }
            continue;
        }
        out.extend(line_writes(family, st, [(pa, ca, sa), (pb, cb, sb)], w, h)?);
    }
    Ok(out)
}

/// WARP clips vertex attributes with the positions and sets up planes for each fan triangle.
fn hal_triangle_writes(family: Family, st: &States, tri: &Tri, w: i64, h: i64) -> Res<Vec<Write>> {
    use crate::model::warp::{Plane, TriCut, cut_tri, fixed_point};

    let [d0, d1, d2] = tri.c;
    let interpolate_alpha = !st.flat && (st.blend.is_some() || st.alphatest.is_some())
        && (d0 >> 24 != d1 >> 24 || d0 >> 24 != d2 >> 24);
    let effects = interpolate_alpha || st.specular || st.fog.is_some();
    let varying_diffuse = !st.flat && (d0 & 0x00ff_ffff != d1 & 0x00ff_ffff || d0 & 0x00ff_ffff != d2 & 0x00ff_ffff);

    let unit = |v, shift| f32::from(u8::try_from((v >> shift) & 255_u32).unwrap_or_default()) / 255.0;
    let [s0, s1, s2] = tri.spec;
    let [d1, d2] = if st.flat { [d0; 2] } else { [d1, d2] };
    let attrs = [(d0, s0), (d1, s1), (d2, s2)].map(|(d, s)| {
        [unit(d, 16), unit(d, 8), unit(d, 0), unit(s, 16), unit(s, 8), unit(s, 0), unit(s, 24), unit(d, 24)]
    });
    let mut out = Vec::new();
    let mut shade = |cover: &[bool], vertices, values: [[f32; 8]; 3]| -> Res<()> {
        let mut planes = [None; 8];
        for (i, plane) in planes.iter_mut().enumerate() {
            let [a, b, c] = values.each_ref().map(|v| v.get(i).copied());
            let (Some(a), Some(b), Some(c)) = (a, b, c) else { return Err(Fail::Bad) };
            *plane = Plane::from_fixed(vertices, [a, b, c])?;
        }
        let [Some(r), Some(g), Some(b), Some(sr), Some(sg), Some(sb), Some(fog), Some(alpha)] = planes else { return Ok(()) };
        hit(if st.flat { clause::D3D7_FLAT } else { clause::D3D7_GOURAUD });
        for mut write in cover_writes(cover, w) {
            let (x, y) = (write.x, write.y);
            let diffuse = [r.at(x, y)?, g.at(x, y)?, b.at(x, y)?];
            let specular = [sr.at(x, y)?, sg.at(x, y)?, sb.at(x, y)?];
            let alpha = if interpolate_alpha { Some(Alpha::Interpolated(alpha.at(x, y)?.clamp(0.0, 1.0))) } else { None };
            write.c = Col::Unit { rgb: hal_mix(st, diffuse, specular, fog.at(x, y)?), alpha };
            out.push(write);
        }
        Ok(())
    };

    match cut_tri(tri.v, attrs, w, h)? {
        TriCut::Whole => {
            let cover = coverage(family, tri.v, w, h)?;
            if !effects {
                return Ok(cover_writes(&cover, w));
            }
            shade(&cover, tri.v.map(fixed_point), attrs)?;
        }
        TriCut::Gone => hit(clause::D3D7_TRI_HW),
        TriCut::Fan { vertices: poly } => {
            hit(clause::D3D7_TRI_HW);
            if !effects && !varying_diffuse {
                let positions: Vec<_> = poly.iter().map(|v| v.pos).collect();
                return Ok(cover_writes(&fan_coverage(&positions, w, h)?, w));
            }
            if let [first, rest @ ..] = poly.as_slice() {
                for pair in rest.windows(2) {
                    let [left, right] = pair else { continue };
                    let vertices = [first, left, right];
                    let positions = vertices.map(|v| v.pos);
                    shade(&fan_coverage(&positions, w, h)?, positions, vertices.map(|v| v.attrs))?;
                }
            }
        }
    }
    Ok(out)
}

/// a software line's pixels in the target from its ends in 28.4 and their colours' bytes: its
/// walk (D3D7.LINE) with the colours stepped from the start (clean-room notes D.3)
fn soft_line(st: &States, e: [(i64, i64); 2], c: [[u8; 4]; 2], w: i64, h: i64) -> Res<Vec<Write>> {
    hit(clause::D3D7_LINE);
    let [ca, cb] = c;
    let mut out = Vec::new();
    let mut store = |(x, y), [b, g, r, a]: [u16; 4]| -> Res<()> {
        if let Some(k) = at(x, y, w, h)? {
            let rgb = [r, g, b].map(|v| Fix88(u32::from(v)));
            let color = Col::Words { rgb, alpha: Some(a) };
            out.push(Write { k, x, y, c: color, offset: 0, fog: None });
        }
        Ok(())
    };
    if ca == cb {
        // A constant attribute needs no accumulation before the first visible pixel.
        let color = ca.map(|v| u16::from(v) << 8);
        let clip = Clip { l: 0, t: 0, r: w, b: h };
        for p in crate::model::d3dim::line_pixels_in(e, st.lastpixel, clip)? {
            store(p, color)?;
        }
    } else {
        hit(clause::D3D7_GOURAUD);
        let walk = crate::model::d3dim::walk_line(e, st.lastpixel)?;
        for (&p, &color) in walk.px.iter().zip(&walk.colours(ca, cb)?) {
            store(p, color)?;
        }
    }
    Ok(out)
}

/// the pixels of one line from end a to end b (its position, colour and specular bytes B, G, R,
/// A): the software rasterizers' walk with its colours stepped from the start (D3D7.GOURAUD,
/// clean-room notes D.3), the HAL's planes along the major axis (D.4)
fn line_writes(family: Family, st: &States, ends: [((i64, i64), [u8; 4], [u8; 4]); 2], w: i64, h: i64) -> Res<Vec<Write>> {
    let [(pa, ca, sa), (pb, cb, sb)] = ends;
    let e = [pa, pb];
    let cover = line(family, e, st.lastpixel, w, h)?;
    let mut out = Vec::new();
    match family {
        Family::Soft { .. } | Family::Ramp => out = soft_line(st, e.map(|(x, y)| (snap16(x), snap16(y))), [ca, cb], w, h)?,
        Family::Hw { .. } if !cover.contains(&true) => {}
        Family::Hw { .. } => {
            // (WARP cuts the line at the viewport first, its attributes as floats: clean-room
            // notes F, MEASURED d3d7dev linecolour-7-tnl, a pixel the cut moves onto 42.500126)
            let unit = |c: [u8; 4], sp: [u8; 4]| -> Res<[f32; 8]> {
                let mut o = [0f32; 8];
                for (v, b) in o.iter_mut().zip(c.iter().chain(&sp)) {
                    *v = f32::from(*b) / 255.0;
                }
                Ok(o)
            };
            let Some(cut) = crate::model::warp::cut_line(e, [unit(ca, sa)?, unit(cb, sb)?], w, h)? else { return Ok(out) };
            let [a0, a1] = cut.a;
            let plane = |i: usize| -> Res<crate::model::warp::LinePlane> {
                let (Some(&p), Some(&q)) = (a0.get(i), a1.get(i)) else { return Err(Fail::Bad) };
                crate::model::warp::LinePlane::from_fixed(cut.v, [p, q])
            };
            let (r, g, b) = (plane(2)?, plane(1)?, plane(0)?);
            let (sr, sg, sbl, sf) = (plane(6)?, plane(5)?, plane(4)?, plane(7)?);
            let [_, _, _, aa] = ca;
            let [_, _, _, ab] = cb;
            let av = if aa != ab { Some(plane(3)?) } else { None };
            let wu = usize::try_from(w).ok().ok_or(Fail::Bad)?.max(1);
            for (k, _) in cover.iter().enumerate().filter(|&(_, &c)| c) {
                let (x, y) = (i64::try_from(k % wu).ok().ok_or(Fail::Bad)?, i64::try_from(k / wu).ok().ok_or(Fail::Bad)?);
                let mix = hal_mix(st, [r.at(x, y)?, g.at(x, y)?, b.at(x, y)?], [sr.at(x, y)?, sg.at(x, y)?, sbl.at(x, y)?], sf.at(x, y)?);
                let alpha = match av {
                    Some(p) => Alpha::Interpolated(p.at(x, y)?.clamp(0.0, 1.0)),
                    None => Alpha::Vertex(aa),
                };
                out.push(Write { k, x, y, c: Col::Unit { rgb: mix, alpha: Some(alpha) }, offset: 0, fog: None });
            }
        }
    }
    Ok(out)
}

/// one channel of a Gouraud-shaded pixel: an earlier fit (C = floor(256 · the exact colour at
/// the span's anchor a), D = trunc(256 · dc/dx), one less for a whole step on a doubled area no
/// power of two) at (px, py) of one channel of 8-bit vertex colors, which crate::model::d3dim
/// now derives from the rasterizer's own arithmetic
pub fn gouraud_channel(v: [(i64, i64); 3], col: [u8; 3], px: i64, py: i64, a: i64) -> Fix88 {
    hit(clause::D3D7_GOURAUD);
    let ch = |i: usize| i128::from(col[i]);
    let p = |i: usize| (i128::from(v[i].0), i128::from(v[i].1));
    let ((x0, y0), (x1, y1), (x2, y2)) = (p(0), p(1), p(2));
    let (c0, c1, c2) = (ch(0), ch(1), ch(2));
    // all in 16ths of a pixel; den: the doubled area in 256ths (non-zero: a drawn triangle)
    let den = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
    let (sx, sy) = (i128::from(a) * 16, i128::from(py) * 16);
    let l1 = (sx - x0) * (y2 - y0) - (x2 - x0) * (sy - y0);
    let l2 = (x1 - x0) * (sy - y0) - (sx - x0) * (y1 - y0);
    let num = c0 * den + l1 * (c1 - c0) + l2 * (c2 - c0);
    // 256 · num / den and 256 · dc/dx = 256 · 16 · g / den, den made positive
    let (num, g, den) = if den < 0 { (-num, -((c1 - c0) * (y2 - y0) - (c2 - c0) * (y1 - y0)), -den) } else { (num, (c1 - c0) * (y2 - y0) - (c2 - c0) * (y1 - y0), den) };
    let c = (256 * num).div_euclid(den);
    let (e, r) = ((4096 * g.abs()) / den, (4096 * g.abs()) % den);
    let mag = if r == 0 && e != 0 && den.count_ones() != 1 { e - 1 } else { e };
    let d = if g < 0 { -mag } else { mag };
    let v = c + (i128::from(px) - i128::from(a)) * d;
    // (0..=0xffff: 8.8 of 0..=255)
    Fix88(u32::try_from(v.clamp(0, 0xffff)).unwrap_or(0))
}

/// one software blend channel in 256th factors, quantized to the target bits
pub fn blend_channel_soft(s: u32, d: u32, fs: u32, fd: u32, bits: u32) -> u32 {
    ((s * fs + d * fd) >> 8).min(255) >> (8 - bits)
}

/// one HAL blend channel in unit factors, rounded to the target bits
pub fn blend_channel_hw(s: f32, d: f32, fs: f32, fd: f32, bits: u32) -> Res<u32> {
    crate::model::warp::unorm(s * fs + d * fd, bits)
}

/// the software blend factors (source, destination) of one channel in 256ths (ONE = 256): s, d,
/// a the 8-bit source, destination and source alpha
pub fn factors_soft(f: (Factor, Factor), s: u32, d: u32, a: u32) -> (u32, u32) {
    let one = |x: Factor| -> u32 {
        match x {
            Factor::Zero => 0,
            Factor::One => 256,
            Factor::SrcColor => s,
            Factor::InvSrcColor => 255 - s,
            Factor::SrcAlpha => a,
            Factor::InvSrcAlpha => 255 - a,
            // (the target has no alpha: it reads as 255)
            Factor::DestAlpha => 255,
            Factor::InvDestAlpha => 0,
            Factor::DestColor => d,
            Factor::InvDestColor => 255 - d,
            // min(a, 1 - dest alpha) = 0
            Factor::SrcAlphaSat => 0,
            // (as the destination factor: 0; as the source one they set both, below)
            Factor::BothSrcAlpha | Factor::BothInvSrcAlpha => 0,
        }
    };
    match f.0 {
        Factor::BothSrcAlpha => (a, 255 - a),
        Factor::BothInvSrcAlpha => (255 - a, a),
        Factor::Zero
        | Factor::One
        | Factor::SrcColor
        | Factor::InvSrcColor
        | Factor::SrcAlpha
        | Factor::InvSrcAlpha
        | Factor::DestAlpha
        | Factor::InvDestAlpha
        | Factor::DestColor
        | Factor::InvDestColor
        | Factor::SrcAlphaSat => (one(f.0), one(f.1)),
    }
}

/// the HAL's blend factors in [0, 1] (the destination's alpha reads as 1)
pub fn factors_hw(f: (Factor, Factor), s: f32, d: f32, a: f32) -> (f32, f32) {
    let one = |x: Factor| -> f32 {
        match x {
            Factor::Zero => 0.0,
            Factor::One => 1.0,
            Factor::SrcColor => s,
            Factor::InvSrcColor => 1.0 - s,
            Factor::SrcAlpha => a,
            Factor::InvSrcAlpha => 1.0 - a,
            Factor::DestAlpha => 1.0,
            Factor::InvDestAlpha => 0.0,
            Factor::DestColor => d,
            Factor::InvDestColor => 1.0 - d,
            Factor::SrcAlphaSat => 0.0,
            Factor::BothSrcAlpha => a,
            Factor::BothInvSrcAlpha => 1.0 - a,
        }
    };
    // either factor BOTHSRCALPHA: (a, 1 - a); else either BOTHINVSRCALPHA: (1 - a, a)
    if f.0 == Factor::BothSrcAlpha || f.1 == Factor::BothSrcAlpha {
        (a, 1.0 - a)
    } else if f.0 == Factor::BothInvSrcAlpha || f.1 == Factor::BothInvSrcAlpha {
        (1.0 - a, a)
    } else {
        (one(f.0), one(f.1))
    }
}

fn draw_tri(dev: &mut Device, st: &States, tri: &Tri) -> Res<()> {
    let family = dev.family;
    let rt = &mut dev.rt;
    let v = tri.v;
    // Two differences of LONG coordinates can require 64 unsigned bits when multiplied.
    let [(ax, ay), (bx, by), (cx, cy)] = v.map(|(x, y)| (i128::from(x), i128::from(y)));
    let area = bx.wrapping_sub(ax).wrapping_mul(cy.wrapping_sub(ay))
        .wrapping_sub(cx.wrapping_sub(ax).wrapping_mul(by.wrapping_sub(ay)));
    // MEASURED (cull golden): D3DCULL_CCW (the default) drops triangles of negative area in
    // screen coordinates (x right, y down; area of v0 v1 v2), CW positive ones
    hit(clause::D3D7_CULL);
    let culled = culled(st.cull, area);
    let drawn = match (st.fill, family) {
        (Fill::Solid, _) => !culled,
        // (points or wireframe of a flat triangle, the HAL's of several colors: not measured)
        // MEASURED (d3d7dev fillcull-*: 8 random triangles under the default CCW culling, every
        // drawer): a culled triangle's wireframe is not drawn, nor the HAL's points; the
        // software rasterizers draw its points
        (Fill::Wireframe, _) | (Fill::Point, Family::Hw { .. }) => !culled,
        (Fill::Point, Family::Soft { .. } | Family::Ramp) => true,
    };
    // MEASURED (d3d7dev zeroarea-*: a line and a point as triangles, every drawer): no area
    // drops a solid triangle only; its points and edges are drawn
    if (area == 0 && st.fill == Fill::Solid) || !drawn {
        return Ok(());
    }
    // MEASURED (d3d7dev zrange: z from -1 to 2 on every device): a triangle with z below 0 or
    // above 1 is not drawn, nor one at 1 except by the T&L HAL
    let z = tri.z;
    hit(clause::D3D7_ZRANGE);
    if !z_range_drawn(z, family == (Family::Hw { tnl: true })) {
        return Ok(());
    }
    let (w, h) = (rt.w, rt.h);
    let writes = match (st.fill, family) {
        (_, Family::Ramp) => {
            let fmt = rt.fmt;
            ramp_writes(&mut dev.spans, &mut dev.heap, st, tri, Prim::Tri, w, h, fmt)?
        }
        (Fill::Solid, Family::Soft { .. }) => soft_writes(st, tri, w, h, rt.fmt)?,
        (Fill::Point, Family::Soft { .. } | Family::Hw { .. }) => point_writes(family, dev.ver, st, tri, w, h)?,
        (Fill::Wireframe, Family::Soft { .. } | Family::Hw { .. }) => {
            let mut mode = GuardCut::Screen;
            if matches!(family, Family::Soft { .. }) && dev.ver == Ver::V7 && !in_guard(&v) {
                let clip = dev.viewport.unwrap_or(Clip { l: 0, t: 0, r: w, b: h });
                if dev.viewport.is_some() && outside_clip(v, clip) {
                    hit(clause::D3D7_WIREFRAME);
                    return Ok(());
                }
                let rgb = tri.c[0] & 0x00ff_ffff;
                let same_rgb = tri.c.into_iter().all(|color| color & 0x00ff_ffff == rgb);
                let stable_states = (st.flat || same_rgb) && rt.depth.is_none()
                    && st.blend.is_none() && st.alphatest.is_none() && st.fog.is_none() && !st.specular;
                let bounded = v.into_iter().all(|(x, y)| x.unsigned_abs().max(y.unsigned_abs()) <= 1 << 22);
                if stable_states && bounded {
                    mode = GuardCut::Edge(clip);
                } else if dev.viewport.is_some() {
                    super::approx(open::D3D7_TRI_CLIP)?;
                }
            }
            edge_writes(family, dev.ver, st, tri, w, h, mode)?
        }
        (Fill::Solid, Family::Hw { .. }) => hal_triangle_writes(family, st, tri, w, h)?,
    };
    paint(dev, st, tri, &writes)
}

/// what a ramp draw is: a triangle in the fill mode, or a line of a line list
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prim {
    Tri,
    Line,
}

/// where a span's pixel lands in memory
enum Walked {
    /// A visible pixel and the store's byte offset relative to its start. A
    /// nonzero offset includes color bytes in adjoining row padding.
    In { k: usize, offset: i8 },
    /// in a row's padding past its right side
    Padding,
    /// past the surface's last byte
    PastEnd,
}

/// the address of pixel (x, y) as a span walks it (past the right side on into the row's padding
/// and the next row, past the last row into the memory after the surface).
fn walked(x: i64, y: i64, w: i64, h: i64, fmt: Fmt) -> Res<Walked> {
    let bad = || Fail::Bad;
    let b = i64::try_from(fmt.bytes()).ok().ok_or_else(bad)?;
    let p = crate::model::ddraw::pitch(w, u32::try_from(fmt.bytes()).ok().ok_or_else(bad)?.wrapping_mul(8));
    // Normalize the column against the pitch before applying the row. This is the
    // quotient and remainder of the byte address without multiplying by y first.
    let column = x.checked_mul(b).ok_or_else(bad)?;
    let row = y.checked_add(column.div_euclid(p)).ok_or_else(bad)?;
    let at = column.rem_euclid(p);
    let end = w.wrapping_mul(b);
    if row < 0 {
        return Err(Fail::Unmodeled(open::D3D7_TRI_CLIP));
    }
    let tail = at.wrapping_add(b);
    if row >= h || row == h.wrapping_sub(1) && tail > p {
        return Ok(Walked::PastEnd);
    }
    if at >= end {
        if tail <= p {
            return Ok(Walked::Padding);
        }
        let k = usize::try_from(row.wrapping_add(1).wrapping_mul(w)).ok().ok_or(Fail::Bad)?;
        let offset = i8::try_from(at.wrapping_sub(p)).ok().ok_or(Fail::Bad)?;
        return Ok(Walked::In { k, offset });
    }
    let byte = at.rem_euclid(b);
    if byte != 0 && !(tail > end && tail <= p) {
        return Err(Fail::Unmodeled(open::D3D7_TRI_CLIP));
    }
    let k = usize::try_from(row.wrapping_mul(w).wrapping_add(at.div_euclid(b))).ok().ok_or(Fail::Bad)?;
    let offset = i8::try_from(byte).ok().ok_or(Fail::Bad)?;
    Ok(Walked::In { k, offset })
}

#[cfg(kani)]
mod span_address_proofs {
    use super::{walked, Fail, Fmt, Walked};

    #[kani::proof]
    fn single_pixel_ramp_second_neighbor_respects_pitch() {
        let fmt = match kani::any::<u8>() & 3 {
            0 => Fmt::R565,
            1 => Fmt::R555,
            2 => Fmt::R24,
            _ => Fmt::X32,
        };
        let arch = if kani::any() { 32 } else { 64 };
        crate::model::set_arch(arch);

        // A model Ramp span can reach the second right neighbor of a 1 × 1 target.
        let destination = walked(2, 0, 1, 1, fmt);
        if arch == 32 && matches!(fmt, Fmt::R565 | Fmt::R555) {
            assert!(matches!(destination, Ok(Walked::Padding)));
        } else {
            assert!(matches!(destination, Ok(Walked::PastEnd)));
        }
    }

    #[kani::proof]
    fn first_ramp_row_nonnegative_columns_classify_for_every_single_row_pitch() {
        let fmt = match kani::any::<u8>() & 3 {
            0 => Fmt::R565,
            1 => Fmt::R555,
            2 => Fmt::R24,
            _ => Fmt::X32,
        };
        crate::model::set_arch(if kani::any() { 32 } else { 64 });
        let w = 1 + i64::from(kani::any::<u8>());
        let x = i64::from(kani::any::<u16>());
        match walked(x, 0, w, 1, fmt).unwrap() {
            Walked::In { k, offset } => {
                assert!(x < w);
                assert_eq!(k, usize::try_from(x).unwrap());
                assert_eq!(offset, 0);
            }
            Walked::Padding | Walked::PastEnd => assert!(x >= w),
        }
    }

    // This includes signed columns several rows away from their logical row.
    #[kani::proof]
    fn aligned_pitch_classifies_every_span_destination() {
        let fmt = match kani::any::<u8>() & 3 {
            0 => Fmt::R565,
            1 => Fmt::R555,
            2 => Fmt::R24,
            _ => Fmt::X32,
        };
        crate::model::set_arch(if kani::any() { 32 } else { 64 });
        let w = 1 + i64::from(kani::any::<u8>());
        let h = 1 + i64::from(kani::any::<u8>());
        let x = i64::from(kani::any::<i16>());
        let y = i64::from(kani::any::<u8>());
        let b = i64::try_from(fmt.bytes()).unwrap();
        let pitch = crate::model::ddraw::pitch(w, u32::try_from(b * 8).unwrap());
        kani::assume(y < h && pitch % b == 0 && x * b + y * pitch >= 0);
        let result = walked(x, y, w, h, fmt).unwrap();
        if let Walked::In { offset, .. } = result {
            assert_eq!(offset, 0);
        }
    }

    // Cover every target column and its immediate neighbors, including the
    // explicit out-of-surface result on the first row.
    #[kani::proof]
    fn neighboring_span_addresses_preserve_store_position() {
        let fmt = match kani::any::<u8>() & 3 {
            0 => Fmt::R565,
            1 => Fmt::R555,
            2 => Fmt::R24,
            _ => Fmt::X32,
        };
        let arch = if kani::any() { 32 } else { 64 };
        crate::model::set_arch(arch);
        let w = 1 + i64::from(kani::any::<u8>());
        let h = 1 + i64::from(kani::any::<u8>());
        let x = i64::from(kani::any::<i16>());
        let y = i64::from(kani::any::<u8>());
        kani::assume((-1..=w).contains(&x) && y < h);
        let answer = walked(x, y, w, h, fmt);
        if x == -1 && y == 0 {
            assert!(matches!(answer, Err(Fail::Unmodeled(_))));
            return;
        }
        let bytes = i64::try_from(fmt.bytes()).unwrap();
        let pitch = crate::model::ddraw::pitch(w, u32::try_from(bytes * 8).unwrap());
        let pad = pitch - w * bytes;
        let answer = answer.unwrap();
        if let Walked::In { k, offset } = &answer {
            let (column, row_delta) = if x == -1 {
                (w - 1, -1)
            } else if x == w {
                (0, 1)
            } else {
                (x, 0)
            };
            let row = y + row_delta;
            assert!((0..w).contains(&column) && (0..h).contains(&row));
            assert_eq!(i64::try_from(*k).unwrap(), row * w + column);
            // Both addresses are relative to the requested row's pitch.
            assert_eq!(x * bytes, row_delta * pitch + column * bytes + i64::from(*offset));
        }
        if (0..w).contains(&x) {
            assert!(matches!(answer, Walked::In { k, offset: 0 } if i64::try_from(k).unwrap() == y * w + x));
        } else if pad >= bytes {
            assert!(matches!(answer, Walked::Padding));
        } else if x == -1 {
            assert!(matches!(answer, Walked::In { k, offset }
                if i64::try_from(k).unwrap() == y * w - 1 && i64::from(offset) == pad));
            assert!(pad == 0 || fmt == Fmt::R24);
        } else if y + 1 == h {
            assert!(matches!(answer, Walked::PastEnd));
        } else {
            assert!(matches!(answer, Walked::In { k, offset }
                if i64::try_from(k).unwrap() == (y + 1) * w && i64::from(offset) == -pad));
            assert!(pad == 0 || fmt == Fmt::R24);
        }
    }
}

/// a ramp draw (crate::model::ramp, from the clean-room notes on d3dim.dll): MEASURED (d3d7rast
/// clip-2-ramp, -zw0, -zw1; d3d7shade *-2-ramp; d3d7dev *-2-ramp) one DrawPrimitives2 batch
/// through the device's span buffer: a triangle clipped at the viewport into a fan, each piece
/// set up and walked by d3dim700's rules; lines, wireframe edges and points as 1-pixel spans;
/// every pixel index 0 (0x8000 in both colour words with z on, the alpha in red's word
/// without) plus the span's specular words, whatever the buffer held there
fn ramp_writes(spans: &mut crate::model::ramp::Spans, heap: &mut Heap, st: &States, tri: &Tri, prim: Prim, w: i64, h: i64, fmt: Fmt) -> Res<Vec<Write>> {
    use crate::model::ramp::{self, Batch, Fill as RFill, Kind, Shading, Tl};
    let [c0, _, _] = tri.c;
    let alpha = c0 >> 24;
    // (several alphas under Gouraud: J changes along the triangle, not worked out)
    let gouraud = !st.flat;
    let zmode = st.zenable || st.zwrite;
    let fill = match (zmode, st.fog) {
        (true, None) => RFill::ZIdx { z: ramp::z_word(tri.z).ok_or(Fail::Bad)? },
        (z_stage, _) => RFill::Either { z_stage },
    };
    let fog = st.fog.map(|fc| [0u32, 8, 16].map(|sh| u16::try_from(fc >> sh & 255).unwrap_or(0)));
    let sh = Shading { fill, j: alpha << 16, gouraud, specular: st.specular, fog };
    let mut b = Batch::begin(spans, sh);
    let inside = |v: &[(i64, i64)]| v.iter().all(|&(x, y)| (0..w.wrapping_mul(16)).contains(&x) && (0..h.wrapping_mul(16)).contains(&y));
    match (prim, st.fill) {
        (Prim::Line, _) => {
            // MEASURED (d3d7dev outlines-2-ramp): no guard band, an end off the viewport cut at
            // its side first (ramp::clip_line), the ends then snapped as any line's,
            // trunc(16·x + 1/2) (clean-room notes D.1)
            let [a, b0, _] = tri.v;
            let tl = |v: (i64, i64)| -> Res<Tl> { Ok(Tl { sx: px16(v.0)?, sy: px16(v.1)?, sz: tri.z, rhw: 1.0, c: 0 }) };
            let (fw, fh) = (f32::from(i16::try_from(w).ok().ok_or(Fail::Bad)?), f32::from(i16::try_from(h).ok().ok_or(Fail::Bad)?));
            let Some(ends) = ramp::clip_line([tl(a)?, tl(b0)?], fw, fh) else { return Ok(Vec::new()) };
            let snap = |v: f32| crate::model::d3dim::trunc(v * 16.0 + 0.5).ok_or(Fail::Bad);
            let [p, q] = ends;
            let e = [(snap(p.sx)?, snap(p.sy)?), (snap(q.sx)?, snap(q.sy)?)];
            hit(clause::D3D7_LINE);
            b.pixels(&crate::model::d3dim::line(e, st.lastpixel)?, w, h, Kind::Tri)?;
        }
        (Prim::Tri, Fill::Solid) => {
            hit(clause::D3D7_TRI_WALK);
            // (the colour as the front end makes it: index 0, the alpha kept)
            let tl = |(v, c): ((i64, i64), u32)| -> Res<Tl> { Ok(Tl { sx: px16(v.0)?, sy: px16(v.1)?, sz: tri.z, rhw: 1.0, c: c & 0xff00_0000 }) };
            let [p0, p1, p2] = [0, 1, 2].map(|i| tri.v.get(i).copied().zip(tri.c.get(i).copied()));
            let (fw, fh) = (f32::from(i16::try_from(w).ok().ok_or(Fail::Bad)?), f32::from(i16::try_from(h).ok().ok_or(Fail::Bad)?));
            let clip = crate::model::d3dim::Clip { l: 0, t: 0, r: w, b: h };
            let (Some(p0), Some(p1), Some(p2)) = (p0, p1, p2) else { return Err(Fail::Bad) };
            for t in ramp::clip([tl(p0)?, tl(p1)?, tl(p2)?], fw, fh) {
                let vert = |q: Tl| crate::model::d3dim::Vert { x: q.sx, y: q.sy, c: [0, 0, 0, u8::try_from(q.c >> 24).unwrap_or(0)] };
                let r = crate::model::d3dim::raster_as(t.map(vert), clip, gouraud, crate::model::d3dim::Attrs::Ramp)?;
                b.tri(r.as_ref())?;
            }
        }
        (Prim::Tri, Fill::Wireframe | Fill::Point) => {
            if st.fill == Fill::Wireframe {
                hit(clause::D3D7_WIREFRAME);
                let [q0, q1, q2] = tri.v;
                let (fw, fh) = (f32::from(i16::try_from(w).ok().ok_or(Fail::Bad)?), f32::from(i16::try_from(h).ok().ok_or(Fail::Bad)?));
                let tl = |v: (i64, i64)| -> Res<Tl> { Ok(Tl { sx: px16(v.0)?, sy: px16(v.1)?, sz: tri.z, rhw: 1.0, c: 0 }) };
                let snap = |v: f32| crate::model::d3dim::trunc(v * 16.0 + 0.5).ok_or(Fail::Bad);
                for e in [[q0, q1], [q1, q2], [q2, q0]] {
                    let e = if inside(&e) {
                        e
                    } else {
                        let [a, c] = e;
                        let Some([p, q]) = ramp::clip_line([tl(a)?, tl(c)?], fw, fh) else { continue };
                        [(snap(p.sx)?, snap(p.sy)?), (snap(q.sx)?, snap(q.sy)?)]
                    };
                    b.pixels(&crate::model::d3dim::line(e, st.lastpixel)?, w, h, Kind::Tri)?;
                }
            } else {
                hit(clause::D3D7_POINT);
                for (x, y) in tri.v {
                    b.pixels(&[(x.wrapping_add(8).div_euclid(16), y.wrapping_add(8).div_euclid(16))], w, h, Kind::Point)?;
                }
            }
        }
    }
    b.end()?;
    let mut out = Vec::with_capacity(b.out.len());
    for q in &b.out {
        let (k, offset) = match walked(q.x, q.y, w, h, fmt)? {
            Walked::In { k, offset } => (k, offset),
            Walked::Padding => continue,
            Walked::PastEnd => {
                *heap = Heap::Overrun;
                continue;
            }
        };
        let [cb, cg, cr] = q.c.map(|v| Fix88(u32::from(v)));
        out.push(Write { k, x: q.x, y: q.y, c: Col::Words { rgb: [cr, cg, cb], alpha: None }, offset, fog: None });
    }
    Ok(out)
}

/// the covered pixels of a target w wide, row by row, their colours left to shade()
fn cover_writes(cover: &[bool], w: i64) -> Vec<Write> {
    let w = usize::try_from(w).unwrap_or(1).max(1);
    cover.iter().enumerate().filter(|&(_, &c)| c).map(|(k, _)| Write { k, x: i64::try_from(k % w).unwrap_or(0), y: i64::try_from(k / w).unwrap_or(0), c: Col::Tri, offset: 0, fog: None }).collect()
}

/// one pixel a primitive writes: its index in the target, its column and row as walked (a
/// software span past the right side writes on into memory: k is where), and its colour R, G,
/// B in 8.8 where the rasterizer gave one
struct Write {
    k: usize,
    x: i64,
    y: i64,
    c: Col,
    /// Store offset from the addressed pixel's first byte.
    offset: i8,
    /// the vertex fog factor here, where it changes across the triangle
    fog: Option<u32>,
}

/// the colour a written pixel carries
#[derive(Clone, Copy, Debug)]
enum Col {
    /// the triangle's: flat, or its Gouraud plane at the pixel
    Tri,
    /// the software rasterizer's span words R, G, B in 8.8
    Words { rgb: [Fix88; 3], alpha: Option<u16> },
    /// the HAL's own float R, G, B (crate::model::warp)
    Unit { rgb: [f32; 3], alpha: Option<Alpha> },
}

/// The diffuse alpha carried by a rasterized fragment.
#[derive(Clone, Copy, Debug)]
enum Alpha {
    SoftwareWord(u16),
    Vertex(u8),
    Interpolated(f32),
}

/// a solid triangle of the RGB or MMX rasterizer (crate::model::d3dim: the setup, edge
/// walk and Gouraud spans of d3dim700): the pixels it writes, a span past the right side on in
/// memory, into the row's padding (a system-memory surface's pitch, DDRAW.PITCH) and then the
/// next row
fn soft_writes(st: &States, tri: &Tri, w: i64, h: i64, fmt: Fmt) -> Res<Vec<Write>> {
    let vert = |i: usize| -> Res<crate::model::d3dim::Vert> {
        let c = tri.c[i];
        let ch = |sh: u32| u8::try_from(c >> sh & 255).unwrap_or(u8::MAX);
        // (a position in 16ths: MEASURED, d3d7dev bigtri-*, farvert-*: inside the guard band
        // −4096..4095, past 2048 pixels too, and past it (the front end's clip at the guard band
        // leaves the pixels in the target as the walk of the whole triangle has them); past 2^20
        // pixels not asked)
        Ok(crate::model::d3dim::Vert { x: px16(tri.v[i].0)? + tri.nudge, y: px16(tri.v[i].1)? + tri.nudge, c: [ch(0), ch(8), ch(16), ch(24)] })
    };
    let clip = crate::model::d3dim::Clip { l: 0, t: 0, r: w, b: h };
    let gouraud = !st.flat;
    hit(clause::D3D7_TRI_WALK);
    let Some(r) = crate::model::d3dim::raster([vert(0)?, vert(1)?, vert(2)?], clip, gouraud)? else { return Ok(Vec::new()) };
    if r.whole_bottom {
        hit(clause::D3D7_TRI_EDGE);
    }
    if r.px.iter().any(|p| p.y > r.px[0].y) {
        hit(clause::D3D7_TRI_TIE);
    }
    if gouraud {
        hit(clause::D3D7_GOURAUD);
    } else {
        hit(clause::D3D7_FLAT);
    }
    // (MEASURED d3d7shade vfog-*: factors that differ walk as a colour channel does)
    let factor = tri.spec.map(|s| u8::try_from(s >> 24).unwrap_or(u8::MAX));
    let [f0, f1, f2] = factor;
    let fogs = if st.fog.is_some() && gouraud && (f0 != f1 || f0 != f2) {
        let mut v = [vert(0)?, vert(1)?, vert(2)?];
        for (v, f) in v.iter_mut().zip(factor) {
            v.c = [f; 4];
        }
        crate::model::d3dim::raster(v, clip, true)?
    } else {
        None
    };
    let walker = r.walker;
    match walker {
        crate::model::d3dim::Walker::NoClip => hit(clause::D3D7_TRI),
        crate::model::d3dim::Walker::Clip => hit(clause::D3D7_TRI_GUARD),
    }
    let mut out = Vec::with_capacity(r.px.len());
    for (n, q) in r.px.iter().enumerate() {
        // Writes past the last row are outside the dumped surface (d3d7spill0..2).
        let (k, offset) = match walked(q.x, q.y, w, h, fmt)? {
            Walked::In { k, offset } => (k, offset),
            Walked::Padding | Walked::PastEnd => continue,
        };
        let f = |i: usize| Fix88(u32::from(q.c[i]));
        let fog = fogs.as_ref().and_then(|r| r.px.get(n)).map(|p| u32::from(p.c[0] >> 8));
        out.push(Write { k, x: q.x, y: q.y, c: Col::Words { rgb: [f(2), f(1), f(0)], alpha: None }, offset, fog });
    }
    let all = out.len() == usize::try_from(w * h).unwrap_or(0);
    if walker == crate::model::d3dim::Walker::Clip && all {
        hit(clause::D3D7_TRI_COVERALL);
    }
    Ok(out)
}

/// the covered pixels of a primitive of one color per vertex written through the pixel pipeline
/// (alpha test, depth, shading, specular, fog, blend or dither)
fn paint(dev: &mut Device, st: &States, tri: &Tri, writes: &[Write]) -> Res<()> {
    let family = dev.family;
    let rt = &mut dev.rt;
    let z = tri.z;
    let zv = match (st.zenable, rt.depth, family) {
        (false, _, _) => None,
        // MEASURED (d3d7dev znoz-*: every drawer): ZENABLE without a z-buffer tests nothing
        (true, None, _) => None,
        (true, Some(dp), Family::Soft { .. } | Family::Ramp) => Some(Zw::Soft(dp)),
        (true, Some(Depth::Z16), Family::Hw { .. }) => Some(Zw::Hw(tri_z_hw(z))),
        (true, Some(Depth::Z24 | Depth::Z32), Family::Hw { .. }) => return Err(Fail::Bad),
    };
    let fmt = rt.fmt;
    let bits = fmt.bits();
    let a = match family {
        Family::Ramp => 0,
        Family::Soft { .. } | Family::Hw { .. } => tri.c[0] >> 24,
    };
    // Colors without specular or fog can use the diffuse planes directly.
    // Triangles with interpolated alpha or either effect supply float attributes.
    let warp = match family {
        Family::Hw { .. } if !st.flat && !st.specular && st.fog.is_none() => {
            let [r, g, b] = [16u32, 8, 0].map(|sh| crate::model::warp::Plane::new(tri.v, tri.c.map(|c| u8::try_from(c >> sh & 255).unwrap_or(0))));
            [r?, g?, b?]
        }
        Family::Hw { .. } | Family::Soft { .. } | Family::Ramp => [None; 3],
    };
    let viewport = dev.viewport.as_ref();
    for wr in writes {
        if viewport.is_some_and(|v| !v.contains(wr.x, wr.y)) {
            continue;
        }
        {
            let (k, px, py) = (wr.k, wr.x, wr.y);
            let pixel = rt.px.get_mut(k).ok_or(Fail::Bad)?;
            let fragment_alpha = match wr.c {
                Col::Unit { alpha, .. } => alpha,
                Col::Words { alpha, .. } => alpha.map(Alpha::SoftwareWord),
                Col::Tri => None,
            };
            // HAL Gouraud spans with interpolated alpha compare it against the
            // normalized reference. Vertex alpha compares as two bytes.
            if let Some((f, aref)) = st.alphatest {
                hit(clause::D3D7_ALPHATEST);
                let passed = match fragment_alpha {
                    Some(Alpha::Interpolated(alpha)) => f.passes(alpha, f32::from(u8::try_from(aref).ok().ok_or(Fail::Bad)?) / 255.0),
                    Some(Alpha::Vertex(alpha)) => f.passes(u32::from(alpha), aref),
                    Some(Alpha::SoftwareWord(alpha)) => f.passes(u32::from(alpha), aref << 8),
                    None => f.passes(a, aref),
                };
                if !passed {
                    continue;
                }
            }
            if let Some(zw) = zv {
                let depth = match zw {
                    Zw::Soft(dp) if !(0..rt.w).contains(&px) => {
                        let bytes: u8 = if dp == Depth::Z16 { 2 } else { 4 };
                        let bits = u32::from(bytes).wrapping_mul(8);
                        let pitch = crate::model::ddraw::pitch(rt.w, bits).div_euclid(i64::from(bytes));
                        let at = py.wrapping_mul(pitch).wrapping_add(px);
                        let col = at.rem_euclid(pitch);
                        let row = usize::try_from(at.div_euclid(pitch)).ok().ok_or(Fail::Bad)?;
                        if col >= rt.w {
                            let col = usize::try_from(col.wrapping_sub(rt.w)).ok().ok_or(Fail::Bad)?;
                            rt.z_pad.get_mut(row).and_then(|p| p.get_mut(col))
                        } else {
                            let width = usize::try_from(rt.w).ok().ok_or(Fail::Bad)?;
                            let col = usize::try_from(col).ok().ok_or(Fail::Bad)?;
                            let slot = row.wrapping_mul(width).wrapping_add(col);
                            rt.z.get_mut(slot)
                        }
                    }
                    Zw::Soft(_) | Zw::Hw(_) => rt.z.get_mut(k),
                }.ok_or(Fail::Bad)?;
                let zv = match zw {
                    Zw::Soft(dp) => tri_z_write(dp, z, *depth),
                    Zw::Hw(v) => v,
                };
                // MEASURED (d3d7shade zfunc-*: every function, z writes on and off, every
                // device): the documented compares
                hit(clause::D3D7_ZTEST);
                hit(if st.zfunc == Cmp::LessEqual { clause::D3D7_ZFUNC } else { clause::D3D7_ZFUNC_ALL });
                if !ztest_drawn(st.zfunc, zv, *depth) {
                    continue;
                }
                *depth = ztest_depth(st.zfunc, zv, *depth, st.zwrite);
            }
            let src = match family {
                // MEASURED (d3d7dev color-*, d3d7shade *-2-ramp): the ramp device draws one
                // color, 0x800080 with alpha 0, whatever the vertices say; no specular; fog acts as if every vertex's fog were 0 (the fog color, in 256ths)
                Family::Ramp => {
                    hit(clause::D3D7_RAMP);
                    match wr.c {
                        Col::Words { rgb, .. } => rgb.map(Shade::Fix),
                        Col::Unit { .. } => return Err(Fail::Bad),
                        Col::Tri => match st.fog {
                            None => [0x80, 0, 0x80],
                            Some(fc) => [16u32, 8, 0].map(|sh| ((fc >> sh & 255) * 255) >> 8),
                        }
                        .map(|c| Shade::Fix(Fix88::whole(c))),
                    }
                }
                Family::Soft { .. } | Family::Hw { .. } => {
                    let mut src = [Shade::Int(0); 3];
                    for ((i, sh), wp) in [16u32, 8, 0].into_iter().enumerate().zip(warp) {
                        let sc = match (wr.c, wp) {
                            (Col::Words { rgb, .. }, _) => Shade::Fix(rgb[i]),
                            (Col::Unit { rgb: u, .. }, _) => Shade::Int(crate::model::warp::unorm(u.get(i).copied().ok_or(Fail::Bad)?, 8)?),
                            (Col::Tri, Some(pl)) => {
                                hit(clause::D3D7_GOURAUD);
                                Shade::Int(crate::model::warp::unorm(pl.at(px, py)?, 8)?)
                            }
                            (Col::Tri, None) => {
                                let [first, second, third] = tri.c.map(|color| color >> sh & 255);
                                if st.flat {
                                    hit(clause::D3D7_FLAT);
                                } else if first != second || first != third {
                                    return Err(Fail::Bad);
                                }
                                Shade::Fix(Fix88::whole(first))
                            }
                        };
                        let mut c = sc.int();
                        // MEASURED (d3d7shade specular-*): the specular color added, saturating
                        if st.specular {
                            hit(clause::D3D7_SPECULAR);
                            c = add_specular(c, tri.spec[0] >> sh & 255);
                        }
                        // MEASURED (d3d7shade fog-*: f every 5 of 0..255): vertex fog by the
                        // specular alpha f toward FOGCOLOR, software in 256ths, the HAL in
                        // floats rounded
                        if let Some(fc) = st.fog {
                            hit(clause::D3D7_FOG);
                            let (f, fv) = (wr.fog.unwrap_or(tri.spec[0] >> 24), fc >> sh & 255);
                            c = match family {
                                Family::Soft { .. } | Family::Ramp => fog_channel_soft(c, f, fv),
                                Family::Hw { .. } => fog_channel_hw(c, f, fv),
                            };
                        }
                        // (a fraction through specular or fog: not measured; a whole value
                        // stays whole, and a specular of 0 without fog adds nothing)
                        let adds = (st.specular && tri.spec[0] >> sh & 255 != 0) || st.fog.is_some();
                        src[i] = match sc {
                            Shade::Fix(_) if !adds => sc,
                            Shade::Fix(f) if f == Fix88::whole(f.int()) => Shade::Fix(Fix88::whole(c)),
                            Shade::Fix(_) | Shade::Int(_) => Shade::Int(c),
                        };
                    }
                    src
                }
            };
            let srcf = src;
            let src = srcf.map(Shade::int);
            let mut stored = *pixel;
            let padding = if wr.offset == 0 {
                None
            } else {
                let n = usize::from(wr.offset.unsigned_abs());
                let row = k.checked_div(usize::try_from(rt.w).ok().ok_or(Fail::Bad)?).ok_or(Fail::Bad)?;
                let visible = 3usize.checked_sub(n).ok_or(Fail::Bad)?;
                let (row, pad_bytes, pixel_bytes) = if wr.offset < 0 {
                    (row.checked_sub(1).ok_or(Fail::Bad)?, 0..n, 0..visible)
                } else {
                    (row, visible..3, n..3)
                };
                let pad = rt.color_pad.get_mut(row).and_then(|p| p.get_mut(..n)).ok_or(Fail::Bad)?;
                let mut bytes = [0; 4];
                bytes.get_mut(pad_bytes.clone()).ok_or(Fail::Bad)?.copy_from_slice(pad);
                let color_bytes = if wr.offset < 0 { n..3 } else { 0..visible };
                let old = stored.to_le_bytes();
                let source = old.get(pixel_bytes.clone()).ok_or(Fail::Bad)?;
                bytes.get_mut(color_bytes.clone()).ok_or(Fail::Bad)?.copy_from_slice(source);
                stored = u32::from_le_bytes(bytes);
                Some((pad, pad_bytes, pixel_bytes, color_bytes))
            };
            let dst = fmt.channels(stored);
            if st.blend.is_some() {
                hit(clause::D3D7_BLEND);
                hit(clause::D3D7_BLEND_OTHER);
                if bits != [8, 8, 8] {
                    hit(clause::D3D7_BLEND16);
                }
            }
            let q: [u32; 3] = match (family, st.blend) {
                // MEASURED (d3d7shade blend-*: 169 factor pairs x 8 pixels x 3 channels,
                // versions 2, 3, 7, RGB, MMX and ramp; blendalpha-*: every 3rd alpha):
                // min(255, (s·Fs + d·Fd) >> 8), on 16 bits with the destination widened by a
                // shift and the result truncated
                (Family::Soft { .. } | Family::Ramp, Some(f)) => {
                    let alpha = match fragment_alpha {
                        Some(Alpha::SoftwareWord(v)) => u32::from(v >> 8),
                        _ => a,
                    };
                    [0, 1, 2].map(|i| {
                        let (fs, fd) = factors_soft(f, src[i], dst[i], alpha);
                        blend_channel_soft(src[i], dst[i], fs, fd, bits[i])
                    })
                },
                // MEASURED: software truncates, or dithers (d3d7shade dither-*, gouraud16-*)
                (Family::Soft { .. } | Family::Ramp, None) => {
                    let dith = st.dither && bits != [8, 8, 8] && family != Family::Ramp;
                    if dith {
                        hit(clause::D3D7_DITHER);
                    }
                    let mut q = [0u32; 3];
                    for i in 0..3 {
                        q[i] = match (dith, srcf[i]) {
                            (false, _) => src[i] >> (8 - bits[i]),
                            (true, Shade::Fix(f)) => dither_fix(f, bits[i], px, py),
                            // (the fraction of a Gouraud color crossing the target: D3D7.GOURAUD)
                            // (a software colour is its span's 8.8 words: an integer here is a slip)
                            (true, Shade::Int(_)) => return Err(Fail::Bad),
                        };
                    }
                    q
                }
                // HAL blends in f32 and packs the result through WARP's UNORM conversion.
                (Family::Hw { .. }, Some(f)) => {
                    let byte_unit = |val: u32, limit: u32| -> Res<f32> {
                        let val = u8::try_from(val).ok().ok_or(Fail::Bad)?;
                        let limit = u8::try_from(limit).ok().ok_or(Fail::Bad)?;
                        Ok(f32::from(val) / f32::from(limit))
                    };
                    let al = match fragment_alpha {
                        Some(Alpha::Interpolated(alpha)) => alpha,
                        Some(Alpha::Vertex(alpha)) => f32::from(alpha) / 255.0,
                        Some(Alpha::SoftwareWord(_)) => return Err(Fail::Bad),
                        None => byte_unit(a, 255)?,
                    };
                    let mut q = [0; 3];
                    for (i, ((((qi, &b), sh), wp), &sc)) in q.iter_mut().zip(&bits).zip(fmt.shifts()).zip(warp).zip(&src).enumerate() {
                        let max = (1u32 << b).wrapping_sub(1);
                        let dq = stored >> sh & max;
                        let s = match (wr.c, wp) {
                            (Col::Unit { rgb, .. }, _) => rgb.get(i).copied().ok_or(Fail::Bad)?,
                            (Col::Tri, Some(pl)) => pl.at(px, py)?,
                            (Col::Tri | Col::Words { .. }, None) | (Col::Words { .. }, Some(_)) => byte_unit(sc, 255)?,
                        }.clamp(0.0, 1.0);
                        let d = byte_unit(dq, max)?;
                        let (fs, fd) = factors_hw(f, s, d, al);
                        *qi = blend_channel_hw(s, d, fs, fd, b)?;
                    }
                    q
                }
                // MEASURED (d3d7dev color-*): the HAL rounds
                (Family::Hw { .. }, None) => {
                    hit(clause::D3D7_HW_COLOR);
                    let mut q = [0u32; 3];
                    for (i, (((qi, wp), &b), &s)) in q.iter_mut().zip(warp).zip(&bits).zip(&src).enumerate() {
                        *qi = match (wr.c, wp) {
                            (Col::Unit { rgb: u, .. }, _) => crate::model::warp::unorm(u.get(i).copied().ok_or(Fail::Bad)?, b)?,
                            (Col::Tri, Some(pl)) => crate::model::warp::unorm(pl.at(px, py)?, b)?,
                            (Col::Tri | Col::Words { .. }, None) | (Col::Words { .. }, Some(_)) => round_to(s, b),
                        };
                    }
                    q
                }
            };
            let packed = fmt.pack(q);
            *pixel = if let Some((pad, pad_bytes, pixel_bytes, color_bytes)) = padding {
                let bytes = packed.to_le_bytes();
                pad.copy_from_slice(bytes.get(pad_bytes).ok_or(Fail::Bad)?);
                let mut value = pixel.to_le_bytes();
                let source = bytes.get(color_bytes).ok_or(Fail::Bad)?;
                value.get_mut(pixel_bytes).ok_or(Fail::Bad)?.copy_from_slice(source);
                u32::from_le_bytes(value)
            } else {
                packed
            };
        }
    }
    Ok(())
}
