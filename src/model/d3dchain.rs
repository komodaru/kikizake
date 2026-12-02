//! Swap chains on the Direct3D 11 device and the display modes of the first output
//! (spec/d3dsync.txt D3DSYNC.CHAIN.*, D3DSYNC.MODES.*): CreateSwapChainForHwnd's validation,
//! GetBuffer, Present and Present1 (the buffers' renaming, the flip model's copy of what is not
//! dirty from the frame presented before), the present count, frame statistics, ResizeBuffers,
//! the containing output, full screen, ResizeTarget, GetDisplayModeList and
//! FindClosestMatchingMode (runner/d3dsync.c).
//!
//! The window is the executor's 64x64 client area, and the output the windows-2025 runner's
//! Microsoft Basic Display Adapter (golden/d3d11dxgi-*): thirteen modes at 64 Hz, the desktop
//! at 1024x768.

use super::d3dres::{desc_words, D3dres, Desc, Resource};
use super::d3dsync::{ix, Side, SyncOp, E_INVALIDARG, INVALID_CALL};
use super::objects::{Id, Slot};
use super::{Fail, Res};
use crate::case::{num, Op};
use crate::spec::{clause, hit};

/// DXGI_ERROR_NOT_FOUND, DXGI_ERROR_UNSUPPORTED, DXGI_ERROR_FRAME_STATISTICS_DISJOINT
pub const NOT_FOUND: u32 = 0x887a_0002;
pub const UNSUPPORTED: u32 = 0x887a_0004;
pub const DISJOINT: u32 = 0x887a_000b;

/// the executor's window's client area (runner/core.c kz_window)
pub const WINDOW: u32 = 64;

/// DXGI_SWAP_EFFECT
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Discard,
    Sequential,
    FlipSequential,
    FlipDiscard,
}

impl Effect {
    pub fn of(e: u32) -> Option<Effect> {
        match e {
            0 => Some(Effect::Discard),
            1 => Some(Effect::Sequential),
            3 => Some(Effect::FlipSequential),
            4 => Some(Effect::FlipDiscard),
            _ => None,
        }
    }
    pub fn flip(self) -> bool {
        matches!(self, Effect::FlipSequential | Effect::FlipDiscard)
    }
    /// GetBuffer takes only buffer 0 (the DISCARD effects)
    pub fn discards(self) -> bool {
        matches!(self, Effect::Discard | Effect::FlipDiscard)
    }
}

/// DXGI_SWAP_CHAIN_DESC1's words, in GetDesc1's order
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChainDesc {
    pub w: u32,
    pub h: u32,
    pub fmt: u32,
    pub stereo: u32,
    pub count: u32,
    pub q: u32,
    pub usage: u32,
    pub buffers: u32,
    pub scaling: u32,
    pub effect: u32,
    pub alpha: u32,
    pub flags: u32,
}

impl ChainDesc {
    pub fn words(&self) -> [u32; 12] {
        [self.w, self.h, self.fmt, self.stereo, self.count, self.q, self.usage, self.buffers, self.scaling, self.effect, self.alpha, self.flags]
    }
}

/// the formats each model's buffers take (D3DSYNC.CHAIN.FORMAT; "DXGI_SWAP_CHAIN_DESC1": the
/// flip model takes R16G16B16A16_FLOAT, B8G8R8A8_UNORM, R8G8B8A8_UNORM and R10G10B10A2_UNORM;
/// MEASURED sc11-format-*: the bit-block transfer model also the two sRGB formats)
const FLIP_FORMATS: [u32; 4] = [87, 28, 24, 10];
const SRGB_FORMATS: [u32; 2] = [29, 91];
/// formats measured refused by both models (sc11-format-*-2, -85, -0)
const REFUSED_FORMATS: [u32; 3] = [2, 85, 0];

/// DXGI_SWAP_CHAIN_FLAG bits measured on each model (sc11-flags-*): taken, refused
const BLT_FLAGS: u32 = 2 | 4 | 0x1000;
const FLIP_FLAGS: u32 = 2 | 4 | 0x40 | 0x800 | 0x1000;
const REFUSED_FLAGS: u32 = 1 | 0x200;

/// whether a buffer format is taken: Ok(true), refused with the HRESULT, or not asked
fn format_verdict(effect: Effect, fmt: u32) -> Res<Result<(), u32>> {
    hit(clause::D3DSYNC_CHAIN_FORMAT);
    let refused = if effect.flip() { INVALID_CALL } else { E_INVALIDARG };
    if FLIP_FORMATS.contains(&fmt) || !effect.flip() && SRGB_FORMATS.contains(&fmt) {
        Ok(Ok(()))
    } else if REFUSED_FORMATS.contains(&fmt) || effect.flip() && SRGB_FORMATS.contains(&fmt) {
        Ok(Err(refused))
    } else {
        Err(Fail::Bad)
    }
}

/// whether flags are taken on a model (D3DSYNC.CHAIN.FLAGS)
fn flags_verdict(effect: Effect, flags: u32) -> Res<Result<(), u32>> {
    let taken = if effect.flip() { FLIP_FLAGS } else { BLT_FLAGS };
    let refused = REFUSED_FLAGS | if effect.flip() { 0 } else { 0x40 | 0x800 };
    if flags & !(taken | refused) != 0 {
        return Err(Fail::Bad);
    }
    Ok(if flags & refused != 0 { Err(INVALID_CALL) } else { Ok(()) })
}

/// CreateSwapChainForHwnd's answer for a description (D3DSYNC.CHAIN): GetDesc1's description
/// (a width or height of 0 the window's) or the HRESULT
pub fn chain_verdict(d: ChainDesc) -> Res<Result<ChainDesc, u32>> {
    hit(clause::D3DSYNC_CHAIN);
    // (the suites ask one stereo, quality, usage: mono, 0, RENDER_TARGET_OUTPUT)
    if d.stereo != 0 || d.q != 0 || d.usage != 0x20 || !matches!(d.count, 1 | 2 | 4 | 8) {
        return Err(Fail::Bad);
    }
    // (MEASURED: sc11-buffers-2-*, -5-*: SEQUENTIAL and DISCARD of 2 and 5 are not swap effects)
    let Some(effect) = Effect::of(d.effect) else {
        return Ok(Err(INVALID_CALL));
    };
    // (MEASURED: sc11-buffers-*: 1 to 16 buffers, the flip model 2 to 16)
    let least = if effect.flip() { 2 } else { 1 };
    if !(least..=16).contains(&d.buffers) {
        return Ok(Err(INVALID_CALL));
    }
    if let Err(hr) = format_verdict(effect, d.fmt)? {
        return Ok(Err(hr));
    }
    // (MEASURED: sc11-samples-*: the flip model is single-sampled)
    if effect.flip() && d.count > 1 {
        return Ok(Err(INVALID_CALL));
    }
    // (MEASURED: sc11-scaling-*: STRETCH only, the flip model NONE too; sc11-alpha-*:
    // UNSPECIFIED and IGNORE)
    let scaling_ok = d.scaling == 0 || effect.flip() && d.scaling == 1;
    if !scaling_ok || !matches!(d.alpha, 0 | 3) {
        return Ok(Err(INVALID_CALL));
    }
    if let Err(hr) = flags_verdict(effect, d.flags)? {
        return Ok(Err(hr));
    }
    let size = |v: u32| if v == 0 { WINDOW } else { v };
    Ok(Ok(ChainDesc { w: size(d.w), h: size(d.h), ..d }))
}

/// a swap chain: its description, its buffers (index 0 the back buffer: what GetBuffer(0) and
/// the views of it name), the present count, full screen
#[derive(Clone, Debug)]
pub struct Chain {
    pub desc: ChainDesc,
    pub bufs: Vec<Id<Resource>>,
    pub presents: u32,
    pub full: bool,
}

impl Chain {
    pub fn effect(&self) -> Res<Effect> {
        Effect::of(self.desc.effect).ok_or(Fail::Bad)
    }
}

/// a buffer of a chain as a texture: one level, the chain's samples, bound as a render target
/// (RENDER_TARGET_OUTPUT)
fn buffer_desc(d: &ChainDesc) -> Desc {
    Desc { dim: 2, w: d.w, h: d.h, da: 1, mips: 1, fmt: d.fmt, usage: 0, bind: 0x20, cpu: 0, misc: 0, count: d.count, q: d.q }
}

fn make_buffers(m: &mut D3dres, d: &ChainDesc) -> Res<Vec<Id<Resource>>> {
    (0..d.buffers).map(|_| {
        Ok(m.res.put_unslotted(Resource::zeroed(buffer_desc(d))?))
    }).collect()
}

/// Present's flags (D3DSYNC.PRESENT): taken or the HRESULT; DXGI_PRESENT TEST 1,
/// DO_NOT_SEQUENCE 2, RESTART 4, DO_NOT_WAIT 8, ALLOW_TEARING 0x400
pub fn present_verdict(effect: Effect, chain_flags: u32, sync: u32, flags: u32) -> Res<Result<(), u32>> {
    hit(clause::D3DSYNC_PRESENT);
    // (MEASURED: sc11-present-*-5-0: a sync interval past 4)
    if sync > 4 {
        return Ok(Err(INVALID_CALL));
    }
    // (MEASURED: sc11-present-*: STEREO_PREFER_RIGHT, STEREO_TEMPORARY_MONO,
    // RESTRICT_TO_OUTPUT and USE_DURATION refused; ALLOW_TEARING taken by the bit-block transfer
    // model, refused by a flip chain made without ALLOW_TEARING)
    const TAKEN: u32 = 1 | 2 | 4 | 8;
    const REFUSED: u32 = 0x10 | 0x20 | 0x40 | 0x200;
    let tearing = flags & 0x400 != 0;
    if flags & !(TAKEN | REFUSED | 0x400) != 0 || tearing && effect.flip() && chain_flags & 0x800 != 0 {
        return Err(Fail::Bad);
    }
    if flags & REFUSED != 0 || tearing && effect.flip() {
        return Ok(Err(INVALID_CALL));
    }
    Ok(Ok(()))
}

/// a rectangle: left, top, right, bottom
pub type Rect = [i64; 4];

/// Present1's parameters (D3DSYNC.PRESENT1): taken or the HRESULT, on a chain of `presents`
/// presents so far and buffers of w x h
pub fn present1_verdict(effect: Effect, presents: u32, (w, h): (u32, u32), dirty: &[Rect], scroll: Option<(Rect, [i64; 2])>) -> Res<Result<(), u32>> {
    hit(clause::D3DSYNC_PRESENT1);
    let partial = !dirty.is_empty() || scroll.is_some();
    let inside = |r: &Rect| r[0] >= 0 && r[1] >= 0 && r[0] < r[2] && r[1] < r[3] && r[2] <= i64::from(w) && r[3] <= i64::from(h);
    // (the suites give dirty rectangles inside the buffers, and scroll the flip and sequential
    // models)
    if !dirty.iter().all(inside) || scroll.is_some() && effect.discards() {
        return Err(Fail::Bad);
    }
    // (MEASURED: sc11-dirty-5, -7: the DISCARD effects take no dirty rectangles; sc11-dirty-3:
    // a flip chain's first present shows the whole buffer)
    if !dirty.is_empty() && effect.discards() || partial && effect.flip() && presents == 0 {
        return Ok(Err(INVALID_CALL));
    }
    // (MEASURED sc11-dirty-14: a bitblt SEQUENTIAL chain's first present takes its dirty
    // rectangles, the whole buffer presented as any bitblt present's)
    // (MEASURED: sc11-dirty-4: the scrolled rectangle's source, the rectangle less the offset,
    // inside the buffer)
    if let Some((r, [dx, dy])) = scroll {
        let [l, tp, rt, b] = r;
        let src = [l.checked_sub(dx), tp.checked_sub(dy), rt.checked_sub(dx), b.checked_sub(dy)];
        let src_inside = match src {
            [Some(sl), Some(st), Some(sr), Some(sb)] => inside(&[sl, st, sr, sb]),
            [None, ..] | [_, None, ..] | [_, _, None, _] | [_, _, _, None] => false,
        };
        if !inside(&r) || !src_inside {
            return Ok(Err(INVALID_CALL));
        }
    }
    Ok(Ok(()))
}

fn n(t: &[String], i: usize) -> Res<u32> {
    t.get(i).and_then(|s| num(s)).and_then(|v| u32::try_from(v).ok()).ok_or(Fail::Bad)
}
fn sn(t: &[String], i: usize) -> Res<i64> {
    t.get(i).and_then(|s| num(s)).ok_or(Fail::Bad)
}
fn count(t: &[String], len: usize) -> Res<()> {
    (t.len() == len).ok_or(Fail::Bad)
}
fn words(w: &[u32]) -> String {
    w.iter().map(|x| format!("{x:x}")).collect::<Vec<_>>().join(" ")
}

/// what a present does to the buffers (D3DSYNC.PRESENT.ROTATE, PRESENT1.COPY): the flip chain's
/// presented buffer takes what its dirty rectangles leave from the frame presented before, then
/// the sequential and flip models' buffers move on by one (each name the next buffer's
/// contents); a DISCARD chain's, and a one-buffer chain's, stay
fn present_buffers(m: &mut D3dres, c: &Chain, dirty: &[Rect], scroll: Option<(Rect, [i64; 2])>) -> Res<()> {
    let effect = c.effect()?;
    let partial = !dirty.is_empty() || scroll.is_some();
    let nb = c.bufs.len();
    if effect == Effect::FlipSequential && partial && nb > 1 {
        hit(clause::D3DSYNC_PRESENT1_COPY);
        let prev = super::filled(&m.res.get(*c.bufs.last().ok_or(Fail::Bad)?)?.subs, 0)?.clone();
        let cur = m.res.get_mut(*c.bufs.first().ok_or(Fail::Bad)?)?;
        let (rb, rows, _) = cur.layout(0)?;
        let el = rb.checked_div(ix(c.desc.w)?).filter(|&e| e > 0).ok_or(Fail::Bad)?;
        let v = super::filled_mut(&mut cur.subs, 0)?;
        let within = |r: &Rect, x: i64, y: i64| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
        let byte = |x: i64, y: i64| -> Res<usize> { ix(y)?.checked_mul(rb).zip(ix(x)?.checked_mul(el)).and_then(|(a, b)| a.checked_add(b)).ok_or(Fail::Bad) };
        for yi in 0..i64::try_from(rows).or(Err(Fail::Bad))? {
            for xi in 0..i64::from(c.desc.w) {
                let at = byte(xi, yi)?;
                if dirty.iter().any(|r| within(r, xi, yi)) {
                    continue;
                }
                // (the scrolled rectangle: the frame before's pixels at its source)
                let from = match scroll {
                    Some((r, [dx, dy])) if within(&r, xi, yi) => {
                        hit(clause::D3DSYNC_PRESENT1_SCROLL);
                        byte(xi.checked_sub(dx).ok_or(Fail::Bad)?, yi.checked_sub(dy).ok_or(Fail::Bad)?)?
                    }
                    Some(_) | None => at,
                };
                let span = |a: usize| a.checked_add(el).map(|e| a..e).ok_or(Fail::Bad);
                v.get_mut(span(at)?).ok_or(Fail::Bad)?.copy_from_slice(prev.get(span(from)?).ok_or(Fail::Bad)?);
            }
        }
    }
    let rotates = match effect {
        Effect::Discard => false,
        Effect::Sequential => nb > 1,
        Effect::FlipSequential | Effect::FlipDiscard => true,
    };
    if rotates {
        hit(clause::D3DSYNC_PRESENT_ROTATE);
        let contents: Vec<(Vec<Option<Vec<u8>>>, Vec<Option<Vec<u8>>>)> = c.bufs.iter().map(|&id| {
            let r = m.res.get(id)?;
            Ok((r.subs.clone(), r.samples.clone()))
        }).collect::<Res<_>>()?;
        for (i, &id) in c.bufs.iter().enumerate() {
            let next = i.checked_add(1).and_then(|j| j.checked_rem(nb)).ok_or(Fail::Bad)?;
            let (subs, samples) = contents.get(next).cloned().ok_or(Fail::Bad)?;
            let r = m.res.get_mut(id)?;
            r.subs = subs;
            r.samples = samples;
        }
    } else {
        hit(clause::D3DSYNC_PRESENT_KEEP);
    }
    Ok(())
}

/// the output's display modes (D3DSYNC.MODES): the Basic Display Adapter's, at 64 Hz,
/// progressive, unscaled
pub const MODES: [(u32, u32); 13] = [(640, 480), (800, 600), (1024, 768), (1152, 864), (1280, 720), (1280, 800), (1280, 1024), (1366, 768), (1440, 900), (1600, 900), (1600, 1200), (1680, 1050), (1920, 1080)];
/// the desktop's mode
pub const DESKTOP: (u32, u32) = (1024, 768);
pub const REFRESH: u32 = 64;
/// the formats the output lists its modes in (MEASURED modes-*: the scan-out formats)
pub const SCANOUT: [u32; 7] = [87, 91, 28, 29, 24, 10, 89];

/// GetDisplayModeList's modes for a format and flags (D3DSYNC.MODES): the modes or the HRESULT
pub fn modes_verdict(fmt: u32, flags: u32) -> Res<Result<Vec<(u32, u32)>, u32>> {
    hit(clause::D3DSYNC_MODES);
    // (MEASURED: modes-87-1, -2, -3: INTERLACED and SCALING add none; modes-87-4: STEREO refused)
    match flags {
        0..=3 => Ok(Ok(if SCANOUT.contains(&fmt) { MODES.to_vec() } else { Vec::new() })),
        4 => Ok(Err(INVALID_CALL)),
        _ => Err(Fail::Bad),
    }
}

/// FindClosestMatchingMode (D3DSYNC.MODES.CLOSEST): the mode (width, height, format) or the
/// HRESULT; `dev` the concerned device given
pub fn closest_verdict(want: [u32; 7], dev: bool) -> Res<Result<(u32, u32, u32), u32>> {
    hit(clause::D3DSYNC_MODES_CLOSEST);
    let [w, h, num, den, fmt, scan, scale] = want;
    // (MEASURED: closest-12, -13: a width without a height; closest-9, -54: a refresh rate of
    // denominator 0 but 0/0; closest-51, -52, -53: unknown scanline orderings and scalings)
    if (w == 0) != (h == 0) || den == 0 && num != 0 || scan > 3 || scale > 2 {
        return Ok(Err(INVALID_CALL));
    }
    // (MEASURED: closest-15, -19, -29..-39, -58, -59: without the device, format 0 is refused and
    // the sRGB formats are not found; with it, format 0 is B8G8R8A8_UNORM and the sRGB formats
    // are found; a format the output lists no mode of: not found, or refused with the device)
    let fmt = match (fmt, dev) {
        (0, false) => return Ok(Err(INVALID_CALL)),
        (0, true) => 87,
        (f, false) if SRGB_FORMATS.contains(&f) => return Ok(Err(NOT_FOUND)),
        (f, _) if SCANOUT.contains(&f) => f,
        (_, false) => return Ok(Err(NOT_FOUND)),
        (_, true) => return Ok(Err(INVALID_CALL)),
    };
    // (MEASURED: closest-2..-5, -40..-50: the mode of the nearest area, the first of the list on
    // a tie; no size asked: the desktop's)
    let (w, h) = if w == 0 { DESKTOP } else { (w, h) };
    // (u32 by u32 fits u64)
    let area = |a: u32, b: u32| u64::from(a).saturating_mul(u64::from(b));
    let want = area(w, h);
    let best = MODES.iter().min_by_key(|(mw, mh)| area(*mw, *mh).abs_diff(want)).ok_or(Fail::Bad)?;
    Ok(Ok((best.0, best.1, fmt)))
}

/// the output modes and closest use: the first of the device's adapter, found once a case
fn any_output(m: &mut D3dres, out: &mut Vec<String>) {
    if !m.sync.output {
        out.push("output adapter dev".into());
        m.sync.output = true;
    }
}

/// a swap chain or display mode line
pub fn op(m: &mut D3dres, which: SyncOp, op: &Op, dev11: bool, out: &mut Vec<String>) -> Res<()> {
    let t = op.tok.as_slice();
    match which {
        SyncOp::Sc11 => {
            count(t, 13)?;
            let v: Vec<u32> = (1..13).map(|i| n(t, i)).collect::<Res<_>>()?;
            let &[w, h, fmt, stereo, count, q, usage, buffers, scaling, effect, alpha, flags] = v.as_slice() else { return Err(Fail::Bad) };
            if !dev11 {
                out.push("nodev".into());
                return Ok(());
            }
            m.sync.chain = None;
            let d = ChainDesc { w, h, fmt, stereo, count, q, usage, buffers, scaling, effect, alpha, flags };
            match chain_verdict(d)? {
                Err(hr) => out.push(format!("sc11 hr {hr:08x}")),
                Ok(d) => {
                    out.push(format!("sc11 = {}", words(&d.words())));
                    let bufs = make_buffers(m, &d)?;
                    m.sync.chain = Some(Chain { desc: d, bufs, presents: 0, full: false });
                }
            }
        }
        SyncOp::Sc11buf => {
            let i = n(t, 1)?;
            let s = super::d3dres::slot::<Resource>(t, 2)?;
            count(t, 3)?;
            let Some(c) = m.sync.chain.clone() else {
                out.push("nochain".into());
                return Ok(());
            };
            // (MEASURED: sc11-getbuffer-*: the DISCARD effects give buffer 0 only)
            hit(clause::D3DSYNC_CHAIN_BUFFER);
            let reach = if c.effect()?.discards() { 1 } else { c.bufs.len() };
            let i = ix(i)?;
            let Some(&id) = c.bufs.get(i).filter(|_| i < reach) else {
                out.push(format!("sc11buf hr {INVALID_CALL:08x}"));
                return Ok(());
            };
            let dev = m.dev.ok_or(Fail::Bad)?;
            out.push(format!("sc11buf = {}", words(&desc_words(dev, &m.res.get(id)?.d))));
            m.res.alias(s, id);
            m.sync.res_side.set(s, Side::A)?;
            m.sync.handles.set(s, None)?;
        }
        SyncOp::Sc11present | SyncOp::Sc11present1 => {
            let one = which == SyncOp::Sc11present1;
            let (sync, flags) = (n(t, 1)?, n(t, 2)?);
            let (dirty, scroll) = if one {
                if t.len() < 11 {
                    return Err(Fail::Bad);
                }
                let k = ix(n(t, 10)?)?;
                if k > 8 || Some(t.len()) != k.checked_mul(4).and_then(|r| r.checked_add(11)) {
                    return Err(Fail::Bad);
                }
                // (four tokens as a rectangle)
                let rect = |w: &[String]| -> Res<Rect> {
                    let v: Vec<i64> = w.iter().map(|s| num(s).ok_or(Fail::Bad)).collect::<Res<_>>()?;
                    let &[l, tp, r, b] = v.as_slice() else { return Err(Fail::Bad) };
                    Ok([l, tp, r, b])
                };
                let dirty: Vec<Rect> = t.get(11..).ok_or(Fail::Bad)?.chunks(4).map(rect).collect::<Res<_>>()?;
                let scroll = if n(t, 3)? != 0 { Some((rect(t.get(4..8).ok_or(Fail::Bad)?)?, [sn(t, 8)?, sn(t, 9)?])) } else { None };
                (dirty, scroll)
            } else {
                count(t, 3)?;
                (Vec::new(), None)
            };
            let Some(c) = m.sync.chain.clone() else {
                out.push("nochain".into());
                return Ok(());
            };
            let effect = c.effect()?;
            let mut verdict = present_verdict(effect, c.desc.flags, sync, flags)?;
            if one && verdict.is_ok() {
                verdict = present1_verdict(effect, c.presents, (c.desc.w, c.desc.h), &dirty, scroll)?;
            }
            let hr = match verdict {
                Ok(()) => {
                    // (DXGI_PRESENT_TEST presents nothing; DO_NOT_SEQUENCE counts, the buffers
                    // stay, "DXGI_PRESENT")
                    if flags & 1 == 0 {
                        hit(clause::D3DSYNC_PRESENT_COUNT);
                        if flags & 2 == 0 {
                            present_buffers(m, &c, &dirty, scroll)?;
                        }
                        if let Some(ch) = m.sync.chain.as_mut() {
                            ch.presents = ch.presents.saturating_add(1);
                        }
                    }
                    0
                }
                Err(hr) => hr,
            };
            // (MEASURED: sc11-*: a flip chain's GetCurrentBackBufferIndex is 0 after every present)
            let index = if effect.flip() {
                hit(clause::D3DSYNC_PRESENT_INDEX);
                " index 0"
            } else {
                ""
            };
            out.push(format!("{} hr {hr:08x}{index}", if one { "present1" } else { "present" }));
        }
        SyncOp::Sc11count | SyncOp::Sc11stats => {
            count(t, 1)?;
            let Some(c) = m.sync.chain.clone() else {
                out.push("nochain".into());
                return Ok(());
            };
            if which == SyncOp::Sc11count {
                hit(clause::D3DSYNC_PRESENT_COUNT);
                out.push(format!("count hr 00000000 {:x}", c.presents));
                return Ok(());
            }
            // (MEASURED: sc11-count-*; "IDXGISwapChain::GetFrameStatistics": a windowed
            // bit-block transfer chain has none; a flip chain none before its first present; what
            // one gives after is the screen's timing, not asked)
            hit(clause::D3DSYNC_STATS);
            match (c.effect()?.flip(), c.presents) {
                (false, _) => out.push(format!("stats hr {UNSUPPORTED:08x}")),
                (true, 0) => out.push(format!("stats hr {DISJOINT:08x}")),
                (true, _) => return Err(Fail::Bad),
            }
        }
        SyncOp::Sc11resize => {
            count(t, 6)?;
            let (k, w, h, f, fl) = (n(t, 1)?, n(t, 2)?, n(t, 3)?, n(t, 4)?, n(t, 5)?);
            let Some(c) = m.sync.chain.clone() else {
                out.push("nochain".into());
                return Ok(());
            };
            // (runner/d3dsync.c: the slots holding the chain's buffers let go, then ClearState)
            for s in Slot::<Resource>::all() {
                if m.res.id(s).is_some_and(|id| c.bufs.contains(&id)) {
                    m.res.empty(s);
                }
            }
            if Slot::all().any(|s| m.views.at(s).is_some_and(|v| c.bufs.contains(&v.res))) {
                return Err(Fail::Bad);
            }
            m.draw = super::d3draster::Draw::default();
            match resize_verdict(&c.desc, k, w, h, f, fl)? {
                Err(hr) => out.push(format!("resize hr {hr:08x}")),
                Ok(d) => {
                    out.push(format!("resize = {}", words(&d.words())));
                    let bufs = make_buffers(m, &d)?;
                    if let Some(ch) = m.sync.chain.as_mut() {
                        ch.desc = d;
                        ch.bufs = bufs;
                    }
                }
            }
        }
        SyncOp::Sc11output => {
            count(t, 1)?;
            if m.sync.chain.is_none() {
                out.push("nochain".into());
                return Ok(());
            }
            hit(clause::D3DSYNC_SCREEN);
            m.sync.output = true;
            out.push("output hr 00000000".into());
        }
        SyncOp::Sc11full => {
            count(t, 2)?;
            let st = n(t, 1)? != 0;
            let Some(c) = m.sync.chain.as_mut() else {
                out.push("nochain".into());
                return Ok(());
            };
            // (MEASURED: sc11-screen-*: the output takes the chain full screen and back)
            hit(clause::D3DSYNC_SCREEN);
            c.full = st;
            out.push(format!("full hr 00000000 get 00000000 {}", u32::from(st)));
        }
        SyncOp::Sc11target => {
            count(t, 6)?;
            (1..6).try_for_each(|i| n(t, i).map(|_| ()))?;
            if m.sync.chain.is_none() {
                out.push("nochain".into());
                return Ok(());
            }
            // (MEASURED: sc11-screen-*: ResizeTarget of a size and refresh rate, or of zeros: the
            // window's, takes them)
            hit(clause::D3DSYNC_SCREEN);
            out.push("target hr 00000000".into());
        }
        SyncOp::Modes => {
            count(t, 3)?;
            let (f, fl) = (n(t, 1)?, n(t, 2)?);
            if !dev11 {
                out.push("nodev".into());
                return Ok(());
            }
            any_output(m, out);
            match modes_verdict(f, fl)? {
                Err(hr) => out.push(format!("modes hr {hr:08x}")),
                Ok(list) => {
                    out.push(format!("modes {}", list.len()));
                    for (w, h) in list {
                        out.push(format!("mode {w} {h} {REFRESH} 1 1 0"));
                    }
                }
            }
        }
        SyncOp::Closest => {
            let withdev = t.get(8).is_some_and(|s| s == "dev");
            count(t, if withdev { 9 } else { 8 })?;
            let mut want = [0u32; 7];
            for (w, i) in want.iter_mut().zip(1..) {
                *w = n(t, i)?;
            }
            if !dev11 {
                out.push("nodev".into());
                return Ok(());
            }
            any_output(m, out);
            match closest_verdict(want, withdev)? {
                Err(hr) => out.push(format!("closest hr {hr:08x}")),
                Ok((w, h, f)) => out.push(format!("closest = {w} {h} {REFRESH} 1 {f} 1 0")),
            }
        }
        SyncOp::Map | SyncOp::Deferred | SyncOp::Device11b | SyncOp::Share | SyncOp::Open | SyncOp::Km | SyncOp::Finish | SyncOp::Getdc | SyncOp::Gdifill | SyncOp::Releasedc | SyncOp::Rast1 => return Err(Fail::Bad),
    }
    Ok(())
}

/// ResizeBuffers (D3DSYNC.CHAIN.RESIZE): the new description or the HRESULT; 0 keeps the count
/// and the format, a width or height of 0 is the window's
pub fn resize_verdict(d: &ChainDesc, k: u32, w: u32, h: u32, f: u32, fl: u32) -> Res<Result<ChainDesc, u32>> {
    hit(clause::D3DSYNC_CHAIN_RESIZE);
    let effect = Effect::of(d.effect).ok_or(Fail::Bad)?;
    // (MEASURED: sc11-resize-*-4, -5: past 16, or one buffer of a flip chain)
    let least = if effect.flip() { 2 } else { 1 };
    if k != 0 && !(least..=16).contains(&k) {
        return Ok(Err(E_INVALIDARG));
    }
    // (MEASURED: sc11-resize-3-6: the flip chain's sRGB format refused as at creation, here
    // E_INVALIDARG)
    if f != 0 && format_verdict(effect, f)?.is_err() {
        return Ok(Err(E_INVALIDARG));
    }
    // (MEASURED: sc11-resize-*-8, -9: FRAME_LATENCY_WAITABLE_OBJECT and ALLOW_TEARING are fixed
    // at creation, "IDXGISwapChain::ResizeBuffers"; the others as at creation)
    const FIXED: u32 = 0x40 | 0x800;
    if (fl ^ d.flags) & FIXED != 0 {
        return Ok(Err(E_INVALIDARG));
    }
    if flags_verdict(effect, fl)?.is_err() {
        return Err(Fail::Bad);
    }
    let size = |v: u32| if v == 0 { WINDOW } else { v };
    Ok(Ok(ChainDesc {
        w: size(w),
        h: size(h),
        fmt: if f == 0 { d.fmt } else { f },
        buffers: if k == 0 { d.buffers } else { k },
        flags: fl,
        ..*d
    }))
}
