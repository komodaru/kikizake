//! Direct3D 11 with DXGI (SPEC.md "Direct3D 11 and DXGI", spec/d3dsync.txt): what a device
//! shares with other devices and with the screen, and the order its work lands in. Maps, deferred
//! contexts and their command lists, shared resources opened on a second device, keyed mutexes,
//! the device contexts of GDI-compatible surfaces, the rasterizer's forced sample count, swap
//! chains on the Direct3D 11 device and the display modes of the first output. The lines act on
//! src/model/d3dres.rs's resource and view slots (runner/d3dsync.c).
//!
//! Sources (Microsoft Learn): "ID3D11DeviceContext::Map", "D3D11_MAP", "D3D11_MAP_FLAG",
//! "ID3D11Device::CreateDeferredContext", "ID3D11DeviceContext::FinishCommandList",
//! "ExecuteCommandList", "ID3D11DeviceContext::UpdateSubresource" (the deferred context's box
//! offset), "IDXGIResource::GetSharedHandle", "IDXGIResource1::CreateSharedHandle",
//! "ID3D11Device::OpenSharedResource", "IDXGIKeyedMutex::AcquireSync", "ReleaseSync",
//! "IDXGISurface1::GetDC", "ReleaseDC", "D3D11_RASTERIZER_DESC1" (ForcedSampleCount),
//! "IDXGIFactory2::CreateSwapChainForHwnd", "DXGI_SWAP_CHAIN_DESC1", "DXGI_SWAP_EFFECT",
//! "IDXGISwapChain::Present", "IDXGISwapChain1::Present1", "DXGI_PRESENT", "ResizeBuffers",
//! "GetFrameStatistics", "GetLastPresentCount", "IDXGIOutput::GetDisplayModeList",
//! "FindClosestMatchingMode". Every rule the documentation leaves open is Windows' answer
//! (golden/d3d11dxgi-*).

use super::d3dres::{slot, D3dres, Resource, View};
use super::objects::{Id, PerSlot, Table};
use super::{Fail, Res};
use crate::case::{num, Op};
use crate::spec::{clause, hit};

/// E_INVALIDARG, E_ACCESSDENIED, E_NOINTERFACE, DXGI_ERROR_INVALID_CALL, WAIT_TIMEOUT,
/// D3D11_ERROR_DEFERRED_CONTEXT_MAP_WITHOUT_INITIAL_DISCARD
pub const E_INVALIDARG: u32 = 0x8007_0057;
pub const E_ACCESSDENIED: u32 = 0x8007_0005;
pub const E_NOINTERFACE: u32 = 0x8000_4002;
pub const INVALID_CALL: u32 = 0x887a_0001;
pub const WAIT_TIMEOUT: u32 = 0x102;
pub const MAP_WITHOUT_DISCARD: u32 = 0x887c_0004;

/// D3D11_MAP_FLAG_DO_NOT_WAIT
const DO_NOT_WAIT: u32 = 0x10_0000;
/// D3D11_RESOURCE_MISC_FLAG
pub const MISC_SHARED: u32 = 2;
pub const MISC_KEYED: u32 = 0x100;
pub const MISC_GDI: u32 = 0x200;
pub const MISC_NTHANDLE: u32 = 0x800;
/// D3D11_CPU_ACCESS_FLAG
const CPU_WRITE: u32 = 0x1_0000;
const CPU_READ: u32 = 0x2_0000;
/// the command lists a case keeps (runner/d3dsync.c LISTS)
pub const LISTS: usize = 4;

crate::model::words! {
    /// the d3dsync commands
    pub enum SyncOp { Map = "map", Deferred = "deferred", Device11b = "device11b", Share = "share", Open = "open", Km = "km", Finish = "finish", Getdc = "getdc", Gdifill = "gdifill", Releasedc = "releasedc", Rast1 = "rast1", Sc11 = "sc11", Sc11buf = "sc11buf", Sc11present = "sc11present", Sc11present1 = "sc11present1", Sc11count = "sc11count", Sc11stats = "sc11stats", Sc11resize = "sc11resize", Sc11output = "sc11output", Sc11full = "sc11full", Sc11target = "sc11target", Modes = "modes", Closest = "closest" }
}

/// the device an object belongs to: the case's (device11) or the second one (device11b)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    #[default]
    A,
    B,
}

/// D3D11_USAGE
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Usage {
    Default,
    Immutable,
    Dynamic,
    Staging,
}

impl Usage {
    pub fn of(u: u32) -> Option<Usage> {
        match u {
            0 => Some(Usage::Default),
            1 => Some(Usage::Immutable),
            2 => Some(Usage::Dynamic),
            3 => Some(Usage::Staging),
            _ => None,
        }
    }
}

/// D3D11_MAP
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MapType {
    Read,
    Write,
    ReadWrite,
    Discard,
    NoOverwrite,
}

impl MapType {
    pub fn of(t: u32) -> Option<MapType> {
        match t {
            1 => Some(MapType::Read),
            2 => Some(MapType::Write),
            3 => Some(MapType::ReadWrite),
            4 => Some(MapType::Discard),
            5 => Some(MapType::NoOverwrite),
            _ => None,
        }
    }
    /// what the mapping gives to read first
    pub fn reads(self) -> bool {
        matches!(self, MapType::Read | MapType::ReadWrite)
    }
    /// whether the executor writes into the mapping
    pub fn writes(self) -> bool {
        !matches!(self, MapType::Read)
    }
}

/// what Map is asked to map: the resource's usage, CPU access, whether it is a buffer, the
/// subresource (inside it or not), and the context's state
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MapAsk {
    pub usage: Usage,
    pub cpu: u32,
    pub buffer: bool,
    pub sub_inside: bool,
    pub ty: u32,
    pub flags: u32,
    /// on a deferred context: whether this list already discarded the resource
    pub deferred: Option<bool>,
}

/// whether Map maps (D3DSYNC.MAP, MAP.FLAGS, MAP.USAGE, MAP.DEFERRED): Ok or the HRESULT
pub fn map_verdict(a: MapAsk) -> Result<MapType, u32> {
    hit(clause::D3DSYNC_MAP);
    // (MEASURED: map-*-*-1; D3D11_MAP_FLAG: DO_NOT_WAIT is the only flag, and it cannot go
    // with DISCARD or NO_OVERWRITE, map-dynamic-4-100000, -5-100000)
    if a.flags & !DO_NOT_WAIT != 0 {
        hit(clause::D3DSYNC_MAP_FLAGS);
        return Err(E_INVALIDARG);
    }
    let ty = MapType::of(a.ty);
    if a.flags == DO_NOT_WAIT && matches!(ty, Some(MapType::Discard | MapType::NoOverwrite)) {
        hit(clause::D3DSYNC_MAP_FLAGS);
        return Err(E_INVALIDARG);
    }
    let Some(ty) = ty else {
        hit(clause::D3DSYNC_MAP_USAGE);
        return Err(E_INVALIDARG);
    };
    if let Some(discarded) = a.deferred {
        // (MEASURED: deferred-map-*; ID3D11DeviceContext::Map on a deferred context: dynamic
        // resources only, DISCARD first, then NO_OVERWRITE)
        hit(clause::D3DSYNC_MAP_DEFERRED);
        return match (a.usage, ty) {
            (Usage::Dynamic, MapType::Discard) if a.sub_inside => Ok(ty),
            (Usage::Dynamic, MapType::NoOverwrite) if a.sub_inside && discarded => Ok(ty),
            (Usage::Dynamic, MapType::NoOverwrite) if a.sub_inside => Err(MAP_WITHOUT_DISCARD),
            (Usage::Dynamic | Usage::Default | Usage::Immutable | Usage::Staging, MapType::Read | MapType::Write | MapType::ReadWrite | MapType::Discard | MapType::NoOverwrite) => Err(E_INVALIDARG),
        };
    }
    hit(clause::D3DSYNC_MAP_USAGE);
    if !a.sub_inside {
        return Err(E_INVALIDARG);
    }
    // (D3D11_USAGE, D3D11_MAP; MEASURED: map-dynamic-*, map-staging-*, map-tex-dynamic-
    // nooverwrite: NO_OVERWRITE maps a dynamic buffer only at feature level 11_0)
    let ok = match (a.usage, ty) {
        (Usage::Dynamic, MapType::Discard) => true,
        (Usage::Dynamic, MapType::NoOverwrite) => a.buffer,
        (Usage::Staging, MapType::Read) => a.cpu & CPU_READ != 0,
        (Usage::Staging, MapType::Write) => a.cpu & CPU_WRITE != 0,
        (Usage::Staging, MapType::ReadWrite) => a.cpu & (CPU_READ | CPU_WRITE) == CPU_READ | CPU_WRITE,
        (Usage::Dynamic, MapType::Read | MapType::Write | MapType::ReadWrite) | (Usage::Staging, MapType::Discard | MapType::NoOverwrite) => false,
        (Usage::Default | Usage::Immutable, _) => false,
    };
    if ok { Ok(ty) } else { Err(E_INVALIDARG) }
}

/// the bytes the executor writes into a mapping: xorshift32 from the seed (0: 0x9e3779b9), the
/// low byte of each step
pub fn map_bytes(seed: u32, n: usize) -> Vec<u8> {
    super::d3dres::xorbytes(if seed == 0 { 0x9e37_79b9 } else { seed }, n)
}

/// a line a deferred context keeps for its command list
#[derive(Clone, Debug)]
pub enum Rec {
    /// a resource or drawing line, with the objects the slots held when it was recorded
    Line { op: Op, res: Box<Table<Resource>>, views: Box<Table<View>> },
    /// a map's write: DISCARD zeroes the subresource first
    Map { res: Id<Resource>, sub: u32, discard: bool, at: usize, bytes: Vec<u8> },
}

/// a deferred context being recorded
#[derive(Debug, Default)]
pub struct Recording {
    lines: Vec<Rec>,
    /// the resources this list discarded (NO_OVERWRITE maps them)
    discarded: Vec<Id<Resource>>,
    /// the context's own drawing state (it begins with the defaults)
    draw: super::d3draster::Draw,
}

/// a shared handle: KMT (GetSharedHandle) or NT (CreateSharedHandle) with its access
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handle {
    Kmt(Id<Resource>),
    Nt(Id<Resource>, u32),
}

/// a keyed mutex: the key it was released with and the device holding it
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Keyed {
    pub key: u32,
    pub holder: Option<Side>,
}

/// AcquireSync from `side` with `key` (D3DSYNC.KEYED): the HRESULT and the mutex after
pub fn acquire(m: Keyed, side: Side, key: u32) -> (u32, Keyed) {
    hit(clause::D3DSYNC_KEYED);
    // (MEASURED: keyed-2, keyed-1, keyed-4; the timeout is WAIT_TIMEOUT whatever its length:
    // the holder is this program, which waits for nothing)
    match m.holder {
        Some(h) if h == side => (INVALID_CALL, m),
        Some(_) => (WAIT_TIMEOUT, m),
        None if m.key != key => (WAIT_TIMEOUT, m),
        None => (0, Keyed { key: m.key, holder: Some(side) }),
    }
}

/// ReleaseSync from `side` with `key` (D3DSYNC.KEYED)
pub fn release(m: Keyed, side: Side, key: u32) -> (u32, Keyed) {
    hit(clause::D3DSYNC_KEYED);
    // (MEASURED: keyed-3, keyed-5)
    if m.holder == Some(side) { (0, Keyed { key, holder: None }) } else { (INVALID_CALL, m) }
}

/// the d3dsync state of a case
#[derive(Debug, Default)]
pub struct Sync {
    pub recording: Option<Recording>,
    pub lists: [Option<Vec<Rec>>; LISTS],
    /// replaying a command list (UpdateSubresource's box offset)
    pub replaying: bool,
    pub dev_b: bool,
    /// each resource slot's device, and each view slot's
    pub res_side: PerSlot<Resource, Side>,
    pub view_side: PerSlot<View, Side>,
    /// each resource slot's shared handle
    pub handles: PerSlot<Resource, Option<Handle>>,
    pub keyed: Vec<(Id<Resource>, Keyed)>,
    /// the surface whose DC is held
    pub dc: Option<Id<Resource>>,
    pub chain: Option<super::d3dchain::Chain>,
    /// the output modes and closest use (found on the device's adapter once a case)
    pub output: bool,
}

impl Sync {
    pub fn keyed_of(&self, id: Id<Resource>) -> Keyed {
        self.keyed.iter().find(|(i, _)| *i == id).map_or_else(Keyed::default, |(_, k)| *k)
    }
    fn set_keyed(&mut self, id: Id<Resource>, k: Keyed) {
        match self.keyed.iter_mut().find(|(i, _)| *i == id) {
            Some((_, m)) => *m = k,
            None => self.keyed.push((id, k)),
        }
    }
}

pub(super) fn n(t: &[String], i: usize) -> Res<u32> {
    t.get(i).and_then(|s| num(s)).and_then(|v| u32::try_from(v).ok()).ok_or(Fail::Bad)
}

/// token i as a count or an offset
fn nu(t: &[String], i: usize) -> Res<usize> {
    ix(n(t, i)?)
}

/// a number as an index (one past usize: a line the executor refuses)
pub(super) fn ix<T: TryInto<usize>>(v: T) -> Res<usize> {
    v.try_into().or(Err(Fail::Bad))
}

/// a line's operation name
pub(super) fn opname(t: &[String]) -> Res<&str> {
    t.first().map(String::as_str).ok_or(Fail::Bad)
}

pub(super) fn count(t: &[String], len: usize) -> Res<()> {
    (t.len() == len).ok_or(Fail::Bad)
}

/// whether an operation through an object of `side` on resource `id` is dropped: a keyed
/// mutex this device does not hold (D3DSYNC.KEYED.DROP)
pub fn keyed_drops(m: &D3dres, id: Id<Resource>, side: Side) -> Res<bool> {
    let r = m.res.get(id)?;
    if r.d.misc & MISC_KEYED == 0 {
        return Ok(false);
    }
    hit(clause::D3DSYNC_KEYED_DROP);
    Ok(m.sync.keyed_of(id).holder != Some(side))
}

/// the lines a deferred context records, and how (D3DSYNC.DEFERRED): Some(handled) when the line
/// was the deferred context's
pub fn record(m: &mut D3dres, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let t = op.tok.as_slice();
    let name = opname(t)?;
    if m.sync.recording.is_none() {
        return Ok(false);
    }
    let line = |m: &D3dres| Rec::Line { op: op.clone(), res: Box::new(m.res.table()), views: Box::new(m.views.table()) };
    let res_at = |m: &D3dres, i: usize| -> Res<Option<(Id<Resource>, Side)>> {
        let s = slot::<Resource>(t, i)?;
        m.res.id(s).map(|id| Ok((id, m.sync.res_side.get(s)?))).transpose()
    };
    match name {
        // (runner/d3dres.c: these go to the deferred context, the device's resources only)
        "update" | "copy" | "copysub" | "resolve" => {
            let at: &[usize] = match name {
                "update" => &[1],
                "copysub" => &[1, 6],
                "copy" | "resolve" => &[1, if name == "copy" { 2 } else { 3 }],
                _ => &[],
            };
            for &i in at {
                match res_at(m, i)? {
                    None => {
                        out.push(format!("{name} nores"));
                        return Ok(true);
                    }
                    Some((_, Side::B)) => return Err(Fail::Bad),
                    Some((_, Side::A)) => {}
                }
            }
            hit(clause::D3DSYNC_DEFERRED);
            let l = line(m);
            m.sync.recording.as_mut().ok_or(Fail::Bad)?.lines.push(l);
            Ok(true)
        }
        // (a clear goes to its view's device's context: the deferred one on the case's device)
        "clear" | "cleards" | "clearuav" => {
            let v = slot::<View>(t, 1)?;
            if m.views.id(v).is_some() && m.sync.view_side.get(v)? == Side::B {
                return Ok(false);
            }
            hit(clause::D3DSYNC_DEFERRED);
            let l = line(m);
            m.sync.recording.as_mut().ok_or(Fail::Bad)?.lines.push(l);
            Ok(true)
        }
        "read" => {
            count(t, 6)?;
            let Some((id, side)) = res_at(m, 1)? else {
                out.push("read nores".into());
                return Ok(true);
            };
            if side == Side::B {
                return Ok(false);
            }
            // (MEASURED: deferred-read; Map of the staging copy on a deferred context: not dynamic)
            let dev = m.dev.ok_or(Fail::Bad)?;
            let r = m.res.get(id)?;
            if let Some(hr) = super::d3dres::staging_refused(dev, r, n(t, 2)?)? {
                out.push(format!("read hr {hr:08x}"));
                return Ok(true);
            }
            hit(clause::D3DSYNC_DEFERRED_READ);
            out.push(format!("read map hr {E_INVALIDARG:08x}"));
            Ok(true)
        }
        _ => match super::d3draster::DrawOp::parse(name) {
            // (the drawing state of a deferred context is its own: the line runs on it now, for
            // what it prints, and again when the list runs; a draw only then)
            Some(d) => {
                hit(clause::D3DSYNC_DEFERRED);
                let l = line(m);
                let dev = m.dev.ok_or(Fail::Bad)?;
                let rec = m.sync.recording.as_mut().ok_or(Fail::Bad)?;
                rec.lines.push(l);
                if d != super::d3draster::DrawOp::Draw {
                    let mut own = std::mem::take(&mut rec.draw);
                    std::mem::swap(&mut m.draw, &mut own);
                    let r = super::d3draster::op(m, dev, d, op, out);
                    std::mem::swap(&mut m.draw, &mut own);
                    m.sync.recording.as_mut().ok_or(Fail::Bad)?.draw = own;
                    r?;
                }
                Ok(true)
            }
            None => Ok(false),
        },
    }
}

/// ExecuteCommandList: the list's lines in order on the immediate context, which then holds its
/// earlier state (restore) or the defaults (D3DSYNC.DEFERRED.EXEC)
fn execute(m: &mut D3dres, list: &[Rec], restore: bool) -> Res<()> {
    hit(clause::D3DSYNC_DEFERRED_EXEC);
    let saved = std::mem::take(&mut m.draw);
    let (res, views) = (m.res.table(), m.views.table());
    let mut sink = Vec::new();
    for r in list {
        match r {
            Rec::Line { op, res: rt, views: vt } => {
                m.res.set_table(**rt);
                m.views.set_table(**vt);
                m.sync.replaying = true;
                let done = m.op(op, &mut sink);
                m.sync.replaying = false;
                done?;
            }
            Rec::Map { res: id, sub, discard, at, bytes } => {
                if keyed_drops(m, *id, Side::A)? {
                    continue;
                }
                let r = m.res.get_mut(*id)?;
                write_mapping(r, *sub, *discard, *at, bytes)?;
            }
        }
    }
    m.res.set_table(res);
    m.views.set_table(views);
    m.draw = if restore { saved } else { super::d3draster::Draw::default() };
    Ok(())
}

/// a map's write into a subresource (DISCARD: the whole of it zeroed first, D3DSYNC.MAP.DISCARD)
fn write_mapping(r: &mut Resource, sub: u32, discard: bool, at: usize, bytes: &[u8]) -> Res<()> {
    let (rb, _, _) = r.layout(sub)?;
    let slot = r.subs.get_mut(ix(sub)?).ok_or(Fail::Bad)?;
    if discard {
        // (a DISCARD's buffer holds undefined bytes: known again only where the map writes all
        // of a buffer, or a texture of one row)
        hit(clause::D3DSYNC_MAP_DISCARD);
        let len = slot.as_ref().map_or(0, Vec::len);
        if at != 0 || bytes.len() != len {
            *slot = None;
            return Ok(());
        }
        *slot = Some(bytes.to_vec());
        return Ok(());
    }
    let Some(v) = slot.as_mut() else { return Ok(()) };
    // (a texture's mapping is its rows at the row pitch: these cases write inside the first row)
    let reach = if r.d.dim == 4 { v.len() } else { rb };
    let end = at.checked_add(bytes.len()).filter(|&e| e <= reach).ok_or(Fail::Bad)?;
    v.get_mut(at..end).ok_or(Fail::Bad)?.copy_from_slice(bytes);
    Ok(())
}

/// the bytes a map reads at `at` (inside the first row of a texture, as write_mapping)
fn read_mapping(r: &Resource, sub: u32, at: usize, len: usize) -> Res<Vec<u8>> {
    let (rb, _, _) = r.layout(sub)?;
    let v = super::filled(&r.subs, ix(sub)?)?;
    let reach = if r.d.dim == 4 { v.len() } else { rb };
    let end = at.checked_add(len).filter(|&e| e <= reach).ok_or(Fail::Bad)?;
    v.get(at..end).map(<[u8]>::to_vec).ok_or(Fail::Bad)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// a d3dsync line
pub fn op(m: &mut D3dres, which: SyncOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
    let t = op.tok.as_slice();
    // (the executor's lines that need no device check theirs first, runner/d3dsync.c)
    let nodev = |out: &mut Vec<String>| {
        hit(clause::D3DRES_NODEV);
        out.push("nodev".into());
    };
    let dev11 = matches!(m.dev, Some(super::d3dres::Dev::D11(_)));
    match which {
        SyncOp::Map => {
            let r = slot::<Resource>(t, 1)?;
            let (sub, ty, flags, seed, at, len) = (n(t, 2)?, n(t, 3)?, n(t, 4)?, n(t, 5)?, nu(t, 6)?, nu(t, 7)?);
            count(t, 8)?;
            if len > 4096 || at > 65536 {
                return Err(Fail::Bad);
            }
            if !dev11 {
                nodev(out);
                return Ok(());
            }
            let Some(id) = m.res.id(r) else {
                out.push("map nores".into());
                return Ok(());
            };
            if m.sync.res_side.get(r)? == Side::B && m.sync.recording.is_some() {
                return Err(Fail::Bad);
            }
            let res = m.res.get(id)?;
            let usage = Usage::of(res.d.usage).ok_or(Fail::Bad)?;
            let deferred = m.sync.recording.as_ref().map(|rec| rec.discarded.contains(&id));
            let ask = MapAsk { usage, cpu: res.d.cpu, buffer: res.d.dim == 4, sub_inside: sub < res.nsubs(), ty, flags, deferred };
            let ty = match map_verdict(ask) {
                Err(hr) => {
                    out.push(format!("map hr {hr:08x}"));
                    return Ok(());
                }
                Ok(ty) => ty,
            };
            let bytes = map_bytes(seed, len);
            if let Some(rec) = m.sync.recording.as_mut() {
                out.push("map ok".into());
                if ty == MapType::Discard {
                    rec.discarded.push(id);
                }
                rec.lines.push(Rec::Map { res: id, sub, discard: ty == MapType::Discard, at, bytes });
                return Ok(());
            }
            let side = m.sync.res_side.get(r)?;
            let dropped = keyed_drops(m, id, side)?;
            let res = m.res.get_mut(id)?;
            if ty.reads() {
                hit(clause::D3DSYNC_MAP_READ);
                out.push(format!("map {}", hex(&read_mapping(res, sub, at, len)?)));
            } else {
                out.push("map ok".into());
            }
            if ty.writes() && !dropped {
                write_mapping(res, sub, ty == MapType::Discard, at, &bytes)?;
            }
        }
        SyncOp::Deferred => {
            if !dev11 {
                nodev(out);
                return Ok(());
            }
            match t.get(1).map(String::as_str) {
                Some("begin") => {
                    count(t, 2)?;
                    hit(clause::D3DSYNC_DEFERRED);
                    m.sync.recording = Some(Recording::default());
                }
                Some(w @ ("finish" | "exec")) => {
                    let l = nu(t, 2)?;
                    let restore = n(t, 3)? != 0;
                    count(t, 4)?;
                    if l >= LISTS {
                        return Err(Fail::Bad);
                    }
                    if w == "finish" {
                        let Some(rec) = m.sync.recording.take() else {
                            hit(clause::D3DSYNC_DEFERRED_NONE);
                            out.push("deferred none".into());
                            return Ok(());
                        };
                        hit(clause::D3DSYNC_DEFERRED);
                        *m.sync.lists.get_mut(l).ok_or(Fail::Bad)? = Some(rec.lines);
                    } else {
                        let Some(list) = m.sync.lists.get(l).cloned().flatten() else {
                            hit(clause::D3DSYNC_DEFERRED_NONE);
                            out.push("deferred nolist".into());
                            return Ok(());
                        };
                        execute(m, &list, restore)?;
                    }
                }
                Some("threading") => {
                    count(t, 2)?;
                    // (MEASURED: threading; WARP makes resources from many threads, and its
                    // command lists are the runtime's own)
                    hit(clause::D3DSYNC_THREADING);
                    out.push("threading 1 0".into());
                }
                _ => return Err(Fail::Bad),
            }
        }
        SyncOp::Device11b => {
            count(t, 1)?;
            if !dev11 {
                nodev(out);
                return Ok(());
            }
            hit(clause::D3DSYNC_SHARE_OPEN);
            m.sync.dev_b = true;
            out.push("device11b ok".into());
        }
        SyncOp::Share => share(m, t, dev11, out)?,
        SyncOp::Open => open(m, t, dev11, out)?,
        SyncOp::Km => {
            let r = slot::<Resource>(t, 1)?;
            let acq = t.get(2).is_some_and(|w| w == "acquire");
            if !(acq || t.get(2).is_some_and(|w| w == "release")) {
                return Err(Fail::Bad);
            }
            count(t, if acq { 5 } else { 4 })?;
            let key = n(t, 3)?;
            if acq {
                n(t, 4)?;
            }
            if !dev11 {
                nodev(out);
                return Ok(());
            }
            let Some(id) = m.res.id(r) else {
                out.push("km nores".into());
                return Ok(());
            };
            if m.res.get(id)?.d.misc & MISC_KEYED == 0 {
                hit(clause::D3DSYNC_KEYED);
                out.push(format!("km qi hr {E_NOINTERFACE:08x}"));
                return Ok(());
            }
            let side = m.sync.res_side.get(r)?;
            let now = m.sync.keyed_of(id);
            let (hr, after) = if acq { acquire(now, side, key) } else { release(now, side, key) };
            m.sync.set_keyed(id, after);
            out.push(format!("km hr {hr:08x}"));
        }
        SyncOp::Finish => {
            count(t, 1)?;
            if !dev11 {
                nodev(out);
                return Ok(());
            }
            // (every line's work is done when the model reads it: the event query waits for
            // nothing more)
            hit(clause::D3DSYNC_SHARE_ORDER);
        }
        SyncOp::Getdc | SyncOp::Releasedc | SyncOp::Gdifill => gdi(m, which, t, dev11, out)?,
        SyncOp::Rast1 => {
            let v: Vec<u32> = (1..12).map(|i| n(t, i)).collect::<Res<_>>()?;
            count(t, 12)?;
            if !dev11 {
                nodev(out);
                return Ok(());
            }
            let Some(desc) = rast1_verdict(&v) else {
                out.push(format!("rast1 hr {E_INVALIDARG:08x}"));
                return Ok(());
            };
            out.push(format!("rast1 = {}", desc.iter().map(|w| format!("{w:x}")).collect::<Vec<_>>().join(" ")));
            let mut words = [0u32; 10];
            words.copy_from_slice(desc.get(..10).ok_or(Fail::Bad)?);
            let forced = desc.get(10).copied().ok_or(Fail::Bad)?;
            match m.sync.recording.as_mut() {
                Some(rec) => {
                    rec.lines.push(Rec::Line { op: op.clone(), res: Box::new(m.res.table()), views: Box::new(m.views.table()) });
                    rec.draw.set_raster(words, forced);
                }
                None => m.draw.set_raster(words, forced),
            }
        }
        SyncOp::Sc11 | SyncOp::Sc11buf | SyncOp::Sc11present | SyncOp::Sc11present1 | SyncOp::Sc11count | SyncOp::Sc11stats | SyncOp::Sc11resize | SyncOp::Sc11output | SyncOp::Sc11full | SyncOp::Sc11target | SyncOp::Modes | SyncOp::Closest => {
            super::d3dchain::op(m, which, op, dev11, out)?;
        }
    }
    Ok(())
}

/// CreateRasterizerState1's description as GetDesc1 gives it back, or refused
/// (D3DSYNC.RAST1): the ten words of CreateRasterizerState, and a forced sample count of 0, 1,
/// 4 or 8 (1 not with multisampling on)
pub fn rast1_verdict(v: &[u32]) -> Option<Vec<u32>> {
    hit(clause::D3DSYNC_RAST1);
    let (head, forced) = (v.get(..10)?, *v.get(10)?);
    let mut d = super::d3d11::normalize(super::d3d11::Kind::Raster, head)?;
    // (MEASURED: rast1-*; WARP takes the counts of its standard patterns 4 and 8, and 1)
    if !matches!(forced, 0 | 1 | 4 | 8) || forced == 1 && d.get(8).is_some_and(|&ms| ms != 0) {
        return None;
    }
    d.push(forced);
    Some(d)
}

/// share <res> kmt | nt <access> (D3DSYNC.SHARE)
fn share(m: &mut D3dres, t: &[String], dev11: bool, out: &mut Vec<String>) -> Res<()> {
    let r = slot::<Resource>(t, 1)?;
    let nt = t.get(2).is_some_and(|w| w == "nt");
    if !(nt || t.get(2).is_some_and(|w| w == "kmt")) {
        return Err(Fail::Bad);
    }
    count(t, if nt { 4 } else { 3 })?;
    let access = if nt { n(t, 3)? } else { 0 };
    if !dev11 {
        out.push("nodev".into());
        return Ok(());
    }
    let Some(id) = m.res.id(r) else {
        out.push("share nores".into());
        return Ok(());
    };
    m.sync.handles.set(r, None)?;
    let misc = m.res.get(id)?.d.misc;
    match share_verdict(misc, nt) {
        Err(hr) => out.push(format!("share hr {hr:08x}")),
        Ok(false) => out.push("share null".into()),
        Ok(true) => {
            m.sync.handles.set(r, Some(if nt { Handle::Nt(id, access) } else { Handle::Kmt(id) }))?;
            out.push("share ok".into());
        }
    }
    Ok(())
}

/// what sharing a resource of `misc` gives (D3DSYNC.SHARE): a handle (true), none (false) or the
/// HRESULT
pub fn share_verdict(misc: u32, nt: bool) -> Result<bool, u32> {
    hit(clause::D3DSYNC_SHARE);
    // (MEASURED: share-*-kmt-*, share-*-nt-*; GetSharedHandle gives NULL for a resource made
    // without SHARED or SHARED_KEYEDMUTEX, and refuses an NT-handle one; CreateSharedHandle
    // takes only an NT-handle one)
    let shared = misc & (MISC_SHARED | MISC_KEYED) != 0;
    let nthandle = misc & MISC_NTHANDLE != 0;
    match (nt, nthandle) {
        (false, true) | (true, false) => Err(E_INVALIDARG),
        (false, false) => Ok(shared),
        (true, true) => Ok(true),
    }
}

/// what opening a handle gives (D3DSYNC.SHARE.OPEN): the resource or the HRESULT
pub fn open_verdict(h: Option<Handle>, nt: bool) -> Result<Id<Resource>, u32> {
    hit(clause::D3DSYNC_SHARE_OPEN);
    // (MEASURED: share-*-nt0-*: a handle made with no access opens with E_ACCESSDENIED; a NULL
    // handle, or one opened as the other kind, with E_INVALIDARG, share-kmt-as-nt, -nt-as-kmt)
    match (h, nt) {
        (Some(Handle::Kmt(id)), false) => Ok(id),
        (Some(Handle::Nt(_, 0)), true) => Err(E_ACCESSDENIED),
        (Some(Handle::Nt(id, _)), true) => Ok(id),
        (Some(Handle::Kmt(_)), true) | (Some(Handle::Nt(..)), false) | (None, _) => Err(E_INVALIDARG),
    }
}

/// open <dst> <src> kmt|nt a|b (D3DSYNC.SHARE.OPEN)
fn open(m: &mut D3dres, t: &[String], dev11: bool, out: &mut Vec<String>) -> Res<()> {
    let (d, s) = (slot::<Resource>(t, 1)?, slot::<Resource>(t, 2)?);
    let nt = t.get(3).is_some_and(|w| w == "nt");
    let b = t.get(4).is_some_and(|w| w == "b");
    if !(nt || t.get(3).is_some_and(|w| w == "kmt")) || !(b || t.get(4).is_some_and(|w| w == "a")) {
        return Err(Fail::Bad);
    }
    count(t, 5)?;
    if !dev11 {
        out.push("nodev".into());
        return Ok(());
    }
    if b && !m.sync.dev_b {
        out.push("open nodev".into());
        return Ok(());
    }
    if m.res.id(s).is_none() {
        out.push("open nores".into());
        return Ok(());
    }
    let id = match open_verdict(m.sync.handles.get(s)?, nt) {
        Err(hr) => {
            out.push(format!("open hr {hr:08x}"));
            return Ok(());
        }
        Ok(id) => id,
    };
    let dev = m.dev.ok_or(Fail::Bad)?;
    let words = super::d3dres::desc_words(dev, &m.res.get(id)?.d);
    out.push(format!("open = {}", words.iter().map(|w| format!("{w:x}")).collect::<Vec<_>>().join(" ")));
    m.res.alias(d, id);
    m.sync.res_side.set(d, if b { Side::B } else { Side::A })?;
    m.sync.handles.set(d, None)?;
    Ok(())
}

/// getdc, gdifill, releasedc (D3DSYNC.GDI)
fn gdi(m: &mut D3dres, which: SyncOp, t: &[String], dev11: bool, out: &mut Vec<String>) -> Res<()> {
    if which == SyncOp::Gdifill {
        let v: Vec<i64> = (1..5).map(|i| t.get(i).and_then(|s| num(s)).ok_or(Fail::Bad)).collect::<Res<_>>()?;
        let &[l, tp, rt, b] = v.as_slice() else { return Err(Fail::Bad) };
        let c = t.get(5).and_then(|s| s.strip_prefix('#')).and_then(|h| u32::from_str_radix(h, 16).ok()).ok_or(Fail::Bad)?;
        count(t, 6)?;
        let Some(id) = m.sync.dc else {
            out.push("gdifill nodc".into());
            return Ok(());
        };
        gdi_fill(m.res.get_mut(id)?, [l, tp, rt, b], c)?;
        return Ok(());
    }
    let r = slot::<Resource>(t, 1)?;
    let get = which == SyncOp::Getdc;
    if get {
        count(t, 3)?;
        n(t, 2)?;
    } else if t.len() == 6 {
        (2..6).try_for_each(|i| t.get(i).and_then(|s| num(s)).map(|_| ()).ok_or(Fail::Bad))?;
    } else {
        count(t, 2)?;
    }
    if !dev11 {
        out.push("nodev".into());
        return Ok(());
    }
    let name = opname(t)?;
    let Some(id) = m.res.id(r) else {
        out.push(format!("{name} nores"));
        return Ok(());
    };
    let d = m.res.get(id)?.d;
    // (MEASURED: gditex-bgra-array; IDXGISurface1 is an interface of a texture of one
    // subresource)
    if d.dim != 2 || d.da != 1 || d.mips != 1 {
        hit(clause::D3DSYNC_GDI);
        out.push(format!("{name} qi hr {E_NOINTERFACE:08x}"));
        return Ok(());
    }
    hit(clause::D3DSYNC_GDI);
    // (MEASURED: gdi-plain, gdi-4, gdi-5; IDXGISurface1::GetDC: a GDI_COMPATIBLE surface, one DC
    // at a time; ReleaseDC: the DC held; the rectangle is not looked at, gdi-3)
    if get {
        if d.misc & MISC_GDI == 0 || m.sync.dc.is_some() {
            out.push(format!("getdc hr {INVALID_CALL:08x}"));
        } else {
            m.sync.dc = Some(id);
            out.push("getdc hr 00000000".into());
        }
    } else if m.sync.dc == Some(id) {
        m.sync.dc = None;
        out.push("releasedc hr 00000000".into());
    } else {
        out.push(format!("releasedc hr {INVALID_CALL:08x}"));
    }
    Ok(())
}

/// FillRect with a solid brush on a surface's DC: the rectangle inside the surface takes the
/// color as B, G, R and an alpha byte of 0 (D3DSYNC.GDI.FILL)
fn gdi_fill(r: &mut Resource, [l, tp, rt, b]: [i64; 4], color: u32) -> Res<()> {
    hit(clause::D3DSYNC_GDI_FILL);
    let (w, h) = (i64::from(r.d.w), i64::from(r.d.h));
    let (rb, _, _) = r.layout(0)?;
    let v = super::filled_mut(&mut r.subs, 0)?;
    let [r8, g8, b8, _] = color.to_le_bytes();
    let px = [r8, g8, b8, 0];
    for y in tp.max(0)..b.min(h) {
        for x in l.max(0)..rt.min(w) {
            let at = ix(y)?.checked_mul(rb).zip(ix(x)?.checked_mul(4)).and_then(|(a, c)| a.checked_add(c)).ok_or(Fail::Bad)?;
            v.get_mut(at..at.checked_add(4).ok_or(Fail::Bad)?).ok_or(Fail::Bad)?.copy_from_slice(&px);
        }
    }
    Ok(())
}

/// what a held DC or a keyed mutex does to a resource line before it runs: Some(()) when the
/// line is dropped (D3DSYNC.GDI.HELD, KEYED.DROP); a dropped read reads its staging copy's zeros
pub fn guard(m: &D3dres, op: &Op, out: &mut Vec<String>) -> Res<Option<()>> {
    let t = op.tok.as_slice();
    let name = opname(t)?;
    let obj = |kind: u8, i: usize| -> Res<Option<(Id<Resource>, Side)>> {
        if kind == b'v' {
            let v = slot::<View>(t, i)?;
            return Ok(match m.views.at(v) {
                Some(view) => Some((view.res, m.sync.view_side.get(v)?)),
                None => None,
            });
        }
        let s = slot::<Resource>(t, i)?;
        m.res.id(s).map(|id| Ok((id, m.sync.res_side.get(s)?))).transpose()
    };
    let objs: Vec<(Id<Resource>, Side)> = match name {
        "clear" | "cleards" | "clearuav" => obj(b'v', 1)?.into_iter().collect(),
        "read" | "update" => obj(b'r', 1)?.into_iter().collect(),
        "copy" => [obj(b'r', 1)?, obj(b'r', 2)?].into_iter().flatten().collect(),
        "copysub" => [obj(b'r', 1)?, obj(b'r', 6)?].into_iter().flatten().collect(),
        "resolve" => [obj(b'r', 1)?, obj(b'r', 3)?].into_iter().flatten().collect(),
        _ => return Ok(None),
    };
    // (an update, copy or resolve names the case's device's resources only: runner/d3dres.c
    // runs them on its context)
    if !matches!(name, "clear" | "cleards" | "clearuav" | "read") && objs.iter().any(|&(_, s)| s == Side::B) {
        return Err(Fail::Bad);
    }
    if let Some(dc) = m.sync.dc && objs.iter().any(|&(id, _)| id == dc) {
        // (MEASURED: gdi-6; a clear of a surface whose DC is held is not run; the other lines
        // on it are not asked)
        if !name.starts_with("clear") {
            return Err(Fail::Bad);
        }
        hit(clause::D3DSYNC_GDI_HELD);
        return Ok(Some(()));
    }
    for &(id, side) in &objs {
        if keyed_drops(m, id, side)? {
            if name == "read" {
                let (rb, rows, slices) = (nu(t, 3)?, nu(t, 4)?, nu(t, 5)?);
                out.push(format!("read {rows} {slices}"));
                for _ in 0..rows.checked_mul(slices).ok_or(Fail::Bad)? {
                    out.push("00".repeat(rb));
                }
            }
            return Ok(Some(()));
        }
    }
    Ok(None)
}

/// where a command list's UpdateSubresource with a box takes its source from: the box's offset
/// into the data (D3DSYNC.DEFERRED.UPDATE; "ID3D11DeviceContext::UpdateSubresource", Remarks:
/// without driver command lists the runtime moves pSrcData by the box's left, top and front)
pub fn deferred_offset(r: &Resource, rp: usize, dp: usize, bx: Option<&[u32]>) -> Res<usize> {
    let Some(&[l, tp, f, ..]) = bx else { return Ok(0) };
    hit(clause::D3DSYNC_DEFERRED_UPDATE);
    let (bw, bh, el) = match r.fmt() {
        Some(fm) if r.d.dim != 4 => (fm.bw.max(1), fm.bh.max(1), ix(fm.bits / 8)?),
        _ => (1, 1, 1),
    };
    let blocks = |v: u32, by: u32| v.checked_div(by).ok_or(Fail::Bad).and_then(ix);
    let at = blocks(l, bw)?.checked_mul(el)
        .zip(blocks(tp, bh)?.checked_mul(rp))
        .zip(ix(f)?.checked_mul(dp))
        .and_then(|((a, b), c)| a.checked_add(b)?.checked_add(c));
    at.ok_or(Fail::Bad)
}
