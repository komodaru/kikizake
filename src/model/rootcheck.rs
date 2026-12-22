//! The serializers' check of a root signature's description: the root flags, the parameters in
//! order, then the static samplers in order, up to the first thing refused ([`Fault`]), and what
//! the error blob says of it (measured, golden d3d12root-*).
use super::rootsig::{DescKind, Param, Range, Sampler, Version};
use crate::spec::{clause, hit};

/// the root flags refused (bit 31 is not looked at) and LOCAL_ROOT_SIGNATURE
const FLAGS_REFUSED: u32 = 0x7fff_f000;
const LOCAL: u32 = 0x80;
/// D3D12_DESCRIPTOR_RANGE_FLAGS and D3D12_ROOT_DESCRIPTOR_FLAGS
const DESCRIPTORS_VOLATILE: u32 = 1;
const DATA_VOLATILE: u32 = 2;
const DATA_STATIC: u32 = 8;
const DATA: u32 = 0xe;
const BOUNDS_CHECKS: u32 = 0x1_0000;
/// D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER
const RANGE_SAMPLER: u32 = 3;
/// D3D12_SAMPLER_FLAGS: UINT_BORDER_COLOR and NON_NORMALIZED_COORDINATES
const UINT_BORDER: u32 = 1;
const UNNORMALIZED: u32 = 2;

/// a register class: t, u, b, s
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Srv,
    Uav,
    Cbv,
    Sampler,
}

impl Class {
    fn of_range(ty: u32) -> Option<Class> {
        match ty {
            0 => Some(Class::Srv),
            1 => Some(Class::Uav),
            2 => Some(Class::Cbv),
            RANGE_SAMPLER => Some(Class::Sampler),
            _ => None,
        }
    }

    fn of_descriptor(kind: DescKind) -> Class {
        match kind {
            DescKind::Cbv => Class::Cbv,
            DescKind::Srv => Class::Srv,
            DescKind::Uav => Class::Uav,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Class::Srv => "SRV",
            Class::Uav => "UAV",
            Class::Cbv => "CBV",
            Class::Sampler => "SAMPLER",
        }
    }
}

/// D3D12_SHADER_VISIBILITY, in the order of its values
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    All,
    Vertex,
    Hull,
    Domain,
    Geometry,
    Pixel,
    Amplification,
    Mesh,
}

impl Stage {
    fn of(v: u32) -> Option<Stage> {
        Some(match v {
            0 => Stage::All,
            1 => Stage::Vertex,
            2 => Stage::Hull,
            3 => Stage::Domain,
            4 => Stage::Geometry,
            5 => Stage::Pixel,
            6 => Stage::Amplification,
            7 => Stage::Mesh,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Stage::All => "ALL",
            Stage::Vertex => "VERTEX",
            Stage::Hull => "HULL",
            Stage::Domain => "DOMAIN",
            Stage::Geometry => "GEOMETRY",
            Stage::Pixel => "PIXEL",
            Stage::Amplification => "AMPLIFICATION",
            Stage::Mesh => "MESH",
        }
    }
}

/// where something stands: a root parameter, a range of its table, or a static sampler
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Param(u32),
    Slot { param: u32, slot: u32 },
    Sampler(u32),
}

impl Place {
    /// "root parameter [0]", its range's too, or "static sampler [0]"
    fn owner(self) -> String {
        match self {
            Place::Param(param) | Place::Slot { param, .. } => format!("root parameter [{param}]"),
            Place::Sampler(sampler) => format!("static sampler [{sampler}]"),
        }
    }

    /// "descriptor table slot [1], root parameter [0]"
    fn slot(self) -> String {
        match self {
            Place::Slot { slot, .. } => format!("descriptor table slot [{slot}], {}", self.owner()),
            Place::Param(_) | Place::Sampler(_) => self.owner(),
        }
    }
}

/// registers first..=last of a class and space that a parameter, range or sampler binds
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub class: Class,
    pub space: u32,
    pub stage: Stage,
    pub first: u32,
    pub last: u32,
    pub place: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    U,
    V,
    W,
}

impl Axis {
    fn name(self) -> &'static str {
        match self {
            Axis::U => "AddressU",
            Axis::V => "AddressV",
            Axis::W => "AddressW",
        }
    }
}

/// why a description is refused; the numbers are the ones the text names (floats as their bits)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// a ParameterType that 1.0 and 1.1 cannot be turned into 1.2 with: nothing is said
    Unconverted,
    RootFlags(u32),
    LocalCombined(u32),
    Visibility(u32, Place),
    LocalVisibility(u32, Place),
    ParamType(u32, u32),
    DescriptorFlags(u32),
    DescriptorData(u32),
    RangeType(u32, Place),
    Mixed(u32),
    NoDescriptors(Place),
    AppendUnbounded(Place),
    Registers(u32, u32, Place),
    Offsets(Place),
    RangeFlags(u32),
    RangeDescriptors(u32),
    RangeData(u32),
    RangeVolatileStatic(u32),
    SamplerRangeData(u32),
    SamplerRangeBounds(u32),
    Filter,
    Address(Axis),
    Bias(u32),
    Anisotropy(u32),
    Comparison,
    MinLod(u32),
    MaxLod(u32),
    SamplerFlags,
    Border,
    BorderFloat,
    UnnormalizedFilter,
    UnnormalizedLod,
    UnnormalizedAddress(Axis),
    /// the binding added, and the one it meets
    Overlap(Binding, Binding),
}

/// what a description taken is told: root constants of no values
pub const NO_CONSTANTS: &str = "Root constants Num32BitValues should be > 0.\n";

impl Fault {
    /// the error blob's text without its terminator, or None (no error blob)
    pub fn text(&self) -> Option<String> {
        Some(match *self {
            Fault::Unconverted => return None,
            Fault::RootFlags(f) => format!("Unsupported bit-flag set (root signature flags {f:x}).\n"),
            Fault::LocalCombined(f) => format!("D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE combined with other flag(s) that don't make sense (root signature flags {f:x}).\n"),
            Fault::Visibility(v, at) => format!("Unsupported ShaderVisibility value {v} ({}).\n", at.owner()),
            Fault::LocalVisibility(v, at) => format!("Local root signatures only support shader visibility flag D3D12_SHADER_VISIBILITY_ALL.  ShaderVisibility value: {v} ({}).\n", at.owner()),
            Fault::ParamType(ty, param) => format!("Unsupported ParameterType value {ty} (root parameter {param})\n"),
            Fault::DescriptorFlags(f) => format!("Unsupported bit-flag set (root descriptor flags {f:x}).\n"),
            Fault::DescriptorData(f) => format!("Root descriptor flags cannot specify more than one DATA_* flag at a time (root descriptor flags {f:x}).\n"),
            Fault::RangeType(ty, at) => format!("Unsupported RangeType value {ty} ({}).\n", at.slot()),
            Fault::Mixed(param) => format!("Samplers cannot be mixed with other resource types in a descriptor table (root parameter [{param}]).\n"),
            Fault::NoDescriptors(at) => format!("NumDescriptors cannot be 0 ({}).\n", at.slot()),
            Fault::AppendUnbounded(at) => format!("Cannot append range with implicit lower bound after an unbounded range ({}).\n", at.slot()),
            Fault::Registers(base, n, at) => format!("Overflow for shader register range: BaseShaderRegister={base}, NumDescriptor={n}; ({}).\n", at.slot()),
            Fault::Offsets(at) => format!("Overflow for descriptor range ({})\n", at.slot()),
            Fault::RangeFlags(f) => format!("Unsupported bit-flag set (descriptor range flags {f:x}).\n"),
            Fault::RangeDescriptors(f) => format!("Descriptor range flags cannot specify more than one DESCRIPTOR_* flag at a time (descriptor range flags {f:x}).\n"),
            Fault::RangeData(f) => format!("Descriptor range flags cannot specify more than one DATA_* flag at a time (descriptor range flags {f:x}).\n"),
            Fault::RangeVolatileStatic(f) => format!("Descriptor range flags cannot specify DESCRIPTORS_VOLATILE with the DATA_STATIC flag at the same time (descriptor range flags {f:x}). DATA_STATIC_WHILE_SET_AT_EXECUTE is fine to combine with DESCRIPTORS_VOLATILE, since DESCRIPTORS_VOLATILE still requires descriptors don't change during execution. \n"),
            Fault::SamplerRangeData(f) => format!("Sampler descriptor ranges can't specify DATA_* flags since there is no data pointed to by samplers (descriptor range flags {f:x}).\n"),
            Fault::SamplerRangeBounds(f) => format!("Sampler descriptor ranges can't specify DESCRIPTORS_STATIC_KEEPING_BUFFER_BOUNDS_CHECKS, since there are no bounds to check (descriptor range flags {f:x}).\n"),
            Fault::Filter => "Static sampler: Filter unrecognized.".into(),
            Fault::Address(axis) => format!("Static sampler: {} unrecognized.", axis.name()),
            Fault::Bias(b) => format!("Static sampler: MipLODBias must be in the range [-16.000000 to 15.990000].  {} specified.", fixed(b)),
            // (compared as unsigned, written as signed: 2^32 - 1 reads -1)
            Fault::Anisotropy(n) => format!("Static sampler: MaxAnisotropy must be in the range [0 to 16].  {} specified.", n.cast_signed()),
            Fault::Comparison => "Static sampler: ComparisonFunc unrecognized.".into(),
            Fault::MinLod(b) => format!("Static sampler: MinLOD be in the range [-INF to +INF].  {} specified.", fixed(b)),
            Fault::MaxLod(b) => format!("MaxLOD be in the range [-INF to +INF].  {} specified.", fixed(b)),
            Fault::SamplerFlags => "Sampler flags contain invalid value. See D3D12_SAMPLER_FLAGS.".into(),
            Fault::Border => "Border color is invalid, see D3D12_STATIC_BORDER_COLOR for valid values".into(),
            Fault::BorderFloat => "Floating point border color is invalid when D3D12_SAMPLER_FLAG_UINT_BORDER_COLOR is specified. *_UINT border colors can still be used without this flag in static samplers, but if specified, then a *_UINT color must be set.".into(),
            Fault::UnnormalizedFilter => "Filter is invalid with non-normalized coordinate sampling. MIN and MAG must be equal, MIP must be point, and Filter cannot be comparison or anisotropy.".into(),
            Fault::UnnormalizedLod => "MinLOD, MaxLOD, and MipLODBias must be 0 when sampling with non-normalized coordinates.".into(),
            Fault::UnnormalizedAddress(axis) => format!("{} is invalid with non-normalized coordinate sampling. AddressU and AddressV must be either CLAMP or BORDER.", axis.name()),
            Fault::Overlap(new, old) => overlap(&new, &old),
        })
    }
}

/// two bindings that meet: the earlier one's visibility reads ALL where the new one's is
fn overlap(new: &Binding, old: &Binding) -> String {
    let seen = if new.stage == Stage::All { Stage::All } else { old.stage }.name();
    let met = match old.place {
        Place::Slot { param, slot } => format!("root parameter[{param}], visibility {seen}, descriptor table slot [{slot}]"),
        Place::Param(_) | Place::Sampler(_) => format!("{}, visibility {seen}", old.place.owner()),
    };
    let tail = match new.place {
        Place::Slot { slot, .. } => format!(", descriptor table slot [{slot}]"),
        Place::Param(_) | Place::Sampler(_) => String::new(),
    };
    format!("Shader register range of type {} ({}, visibility {}{tail}) overlaps with another shader register range ({met}).\n", new.class.name(), new.place.owner(), new.stage.name())
}

/// a float's bits as msvcrt's %f writes them
fn fixed(bits: u32) -> String {
    let v = f32::from_bits(bits);
    let sign = if v.is_sign_negative() { "-" } else { "" };
    if bits == 0xffc0_0000 {
        "-1.#IND00".into()
    } else if v.is_nan() {
        format!("{sign}1.#QNAN0")
    } else if v.is_infinite() {
        format!("{sign}1.#INF00")
    } else {
        format!("{v:.6}")
    }
}

/// a range as 1.1 has it: 1.0's is volatile, its data too (a sampler has none)
pub fn upgraded(ver: Version, r: &Range) -> Range {
    if ver.flagged() {
        return *r;
    }
    Range { flags: if r.ty == RANGE_SAMPLER { DESCRIPTORS_VOLATILE } else { DESCRIPTORS_VOLATILE | DATA_VOLATILE }, ..*r }
}

/// a root descriptor's flags as 1.1 has them: 1.0's data is volatile
pub fn upgraded_descriptor(ver: Version, flags: u32) -> u32 {
    if ver.flagged() { flags } else { DATA_VOLATILE }
}

/// what the serializers make of a description: taken (with [`NO_CONSTANTS`] said of it or not),
/// or its first fault
pub fn verify(ver: Version, flags: u32, ps: &[Param], ss: &[Sampler]) -> Result<Option<&'static str>, Fault> {
    hit(clause::D3D12_ROOTSIG_VALID);
    // (1.0 and 1.1 are turned into 1.2 before anything is checked)
    if !ver.sampler_flagged() && ps.iter().any(|p| matches!(p, Param::Other { .. })) {
        return Err(Fault::Unconverted);
    }
    if flags & FLAGS_REFUSED != 0 {
        return Err(Fault::RootFlags(flags));
    }
    if flags & LOCAL != 0 && flags != LOCAL {
        return Err(Fault::LocalCombined(flags));
    }
    let local = flags == LOCAL;
    let mut bound = Vec::new();
    let mut said = None;
    for (param, p) in (0u32..).zip(ps) {
        let at = Place::Param(param);
        let (Param::Table { vis, .. } | Param::Constants { vis, .. } | Param::Desc { vis, .. } | Param::Other { vis, .. }) = p;
        let stage = visible(*vis, local, at)?;
        let mut root = |class, space, reg| bind(&mut bound, Binding { class, space, stage, first: reg, last: reg, place: at });
        match p {
            Param::Constants { reg, space, n, .. } => {
                root(Class::Cbv, *space, *reg)?;
                if *n == 0 {
                    said = Some(NO_CONSTANTS);
                }
            }
            Param::Desc { kind, reg, space, flags, .. } => {
                descriptor_flags(upgraded_descriptor(ver, *flags))?;
                root(Class::of_descriptor(*kind), *space, *reg)?;
            }
            Param::Table { ranges, .. } => {
                table(ranges, param)?;
                for (slot, r) in (0u32..).zip(ranges) {
                    let r = upgraded(ver, r);
                    let place = Place::Slot { param, slot };
                    let class = range_flags(&r, place)?;
                    // (UINT_MAX descriptors: unbounded, to the last register)
                    let last = if r.n == u32::MAX { u32::MAX } else { r.base.saturating_add(r.n.saturating_sub(1)) };
                    bind(&mut bound, Binding { class, space: r.space, stage, first: r.base, last, place })?;
                }
            }
            Param::Other { ty, .. } => return Err(Fault::ParamType(*ty, param)),
        }
    }
    for (n, s) in (0u32..).zip(ss) {
        let place = Place::Sampler(n);
        let stage = visible(s.vis, local, place)?;
        sampler(s)?;
        if ver.sampler_flagged() {
            sampler_flags(s)?;
        }
        bind(&mut bound, Binding { class: Class::Sampler, space: s.space, stage, first: s.reg, last: s.reg, place })?;
    }
    Ok(said)
}

fn visible(vis: u32, local: bool, at: Place) -> Result<Stage, Fault> {
    match Stage::of(vis) {
        None => Err(Fault::Visibility(vis, at)),
        Some(stage) if local && stage != Stage::All => Err(Fault::LocalVisibility(vis, at)),
        Some(stage) => Ok(stage),
    }
}

fn descriptor_flags(f: u32) -> Result<(), Fault> {
    if f & !DATA != 0 {
        Err(Fault::DescriptorFlags(f))
    } else if (f & DATA).count_ones() > 1 {
        Err(Fault::DescriptorData(f))
    } else {
        Ok(())
    }
}

/// a range's flags, and the class it binds
fn range_flags(r: &Range, at: Place) -> Result<Class, Fault> {
    let f = r.flags;
    let class = Class::of_range(r.ty).ok_or(Fault::RangeType(r.ty, at))?;
    if f & !(DESCRIPTORS_VOLATILE | DATA | BOUNDS_CHECKS) != 0 {
        return Err(Fault::RangeFlags(f));
    }
    if f & DESCRIPTORS_VOLATILE != 0 && f & BOUNDS_CHECKS != 0 {
        return Err(Fault::RangeDescriptors(f));
    }
    if class == Class::Sampler {
        return if f & DATA != 0 {
            Err(Fault::SamplerRangeData(f))
        } else if f & BOUNDS_CHECKS != 0 {
            Err(Fault::SamplerRangeBounds(f))
        } else {
            Ok(class)
        };
    }
    if (f & DATA).count_ones() > 1 {
        Err(Fault::RangeData(f))
    } else if f & DESCRIPTORS_VOLATILE != 0 && f & DATA_STATIC != 0 {
        Err(Fault::RangeVolatileStatic(f))
    } else {
        Ok(class)
    }
}

/// a table's ranges before any of them is bound: their types, their registers and the offsets
/// they take (one that appends follows the range before it)
fn table(ranges: &[Range], param: u32) -> Result<(), Fault> {
    let (mut samplers, mut others) = (false, false);
    // where a range that appends starts, None after an unbounded one
    let mut next = Some(0u64);
    for (slot, r) in (0u32..).zip(ranges) {
        let at = Place::Slot { param, slot };
        if Class::of_range(r.ty).ok_or(Fault::RangeType(r.ty, at))? == Class::Sampler {
            samplers = true;
        } else {
            others = true;
        }
        if samplers && others {
            return Err(Fault::Mixed(param));
        }
        if r.n == 0 {
            return Err(Fault::NoDescriptors(at));
        }
        let start = if r.offset == u32::MAX { next.ok_or(Fault::AppendUnbounded(at))? } else { u64::from(r.offset) };
        if r.n == u32::MAX {
            next = None;
            continue;
        }
        if r.base.checked_add(r.n.saturating_sub(1)).is_none() {
            return Err(Fault::Registers(r.base, r.n, at));
        }
        let end = start.saturating_add(u64::from(r.n));
        if end > 1 << 32 {
            return Err(Fault::Offsets(at));
        }
        next = Some(end);
    }
    Ok(())
}

/// a static sampler's fields as 1.0 has them
fn sampler(s: &Sampler) -> Result<(), Fault> {
    hit(clause::D3D12_ROOTSIG_SAMPLER);
    // (point or linear min (0x10), mag (4) and mip (1), or ANISOTROPIC (0x55), with a reduction
    // (0x80 comparison, 0x100 minimum, 0x180 maximum))
    let base = s.filter & !0x180;
    if base & !0x15 != 0 && base != 0x55 {
        return Err(Fault::Filter);
    }
    for (mode, axis) in s.address.into_iter().zip([Axis::U, Axis::V, Axis::W]) {
        if !(1..=5).contains(&mode) {
            return Err(Fault::Address(axis));
        }
    }
    if !(-16.0..=15.99).contains(&f32::from_bits(s.bias)) {
        return Err(Fault::Bias(s.bias));
    }
    if s.aniso > 16 {
        return Err(Fault::Anisotropy(s.aniso));
    }
    if s.filter & 0x180 == 0x80 && !(1..=8).contains(&s.cmp) {
        return Err(Fault::Comparison);
    }
    if f32::from_bits(s.min_lod).is_nan() {
        return Err(Fault::MinLod(s.min_lod));
    }
    if f32::from_bits(s.max_lod).is_nan() {
        return Err(Fault::MaxLod(s.max_lod));
    }
    Ok(())
}

/// what 1.2's sampler flags ask of the fields
fn sampler_flags(s: &Sampler) -> Result<(), Fault> {
    hit(clause::D3D12_ROOTSIG_SAMPLERFLAGS);
    if s.flags == 0 {
        return Ok(());
    }
    if s.flags & !(UINT_BORDER | UNNORMALIZED) != 0 {
        return Err(Fault::SamplerFlags);
    }
    if s.border > 4 {
        return Err(Fault::Border);
    }
    if s.flags & UINT_BORDER != 0 && !matches!(s.border, 0 | 3 | 4) {
        return Err(Fault::BorderFloat);
    }
    if s.flags & UNNORMALIZED == 0 {
        return Ok(());
    }
    if !matches!(s.filter & !0x180, 0 | 0x14) || s.filter & 0x180 == 0x80 {
        return Err(Fault::UnnormalizedFilter);
    }
    if [s.min_lod, s.max_lod, s.bias].into_iter().any(|b| f32::from_bits(b) != 0.0) {
        return Err(Fault::UnnormalizedLod);
    }
    for (mode, axis) in s.address.into_iter().zip([Axis::U, Axis::V]) {
        if !matches!(mode, 3 | 4) {
            return Err(Fault::UnnormalizedAddress(axis));
        }
    }
    Ok(())
}

/// adds a binding, unless a register of its class and space is bound already where their
/// visibilities meet. Of several it meets, the one named has the new one's own visibility, else
/// the least visibility, and of those the least first register
fn bind(bound: &mut Vec<Binding>, new: Binding) -> Result<(), Fault> {
    let meets = |old: &&Binding| {
        new.class == old.class && new.space == old.space && new.first <= old.last && old.first <= new.last && (new.stage == old.stage || new.stage == Stage::All || old.stage == Stage::All)
    };
    if let Some(old) = bound.iter().filter(meets).min_by_key(|old| (old.stage != new.stage, old.stage, old.first)) {
        return Err(Fault::Overlap(new, *old));
    }
    bound.push(new);
    Ok(())
}
