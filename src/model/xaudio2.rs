//! XAudio2 (spec/xaudio2.txt): validation, voice graph state, operation-set deferral,
//! deterministic processing-pass observations, and the stock XAPO/HRTF objects. Audio rendering
//! itself is intentionally not a signal: `xasleep` is only a processing-pass boundary, and the
//! generated buffers are small enough that one pass settles the public state printed by the runner.

use super::{Api, Fail, Res};
use crate::case::{num, Op};
use crate::spec::{clause, hit};
use std::collections::{HashMap, HashSet};

const S_OK: u32 = 0;
const E_INVALIDARG: u32 = 0x8007_0057;
const E_NOTIMPL: u32 = 0x8000_4001;
const E_NOINTERFACE: u32 = 0x8000_4002;
const E_OUTOFMEMORY: u32 = 0x8007_000e;
const E_NOT_SUPPORTED: u32 = 0x8007_0032;
const XA_E_INVALID_CALL: u32 = 0x8896_0001;
const XA_E_FORMAT_UNSUPPORTED: u32 = 0x8897_0001;
const INVALID_OPSET: u32 = 0xffff_ffff;
const USEFILTER: u32 = 8;
const NOPITCH: u32 = 2;
const NOPLAYTAIL: u32 = 4;

crate::model::words! {
    /// runner/xaudio2.c's command words
    pub enum XaOp {
        Xa = "xa", Xaqi = "xaqi", Xaquantum = "xaquantum", Xaprocessor = "xaprocessor",
        Xareg = "xareg", Xaunreg = "xaunreg", Xastart = "xastart", Xastop = "xastop",
        Xacommit = "xacommit", Xaperf = "xaperf", Xadebug = "xadebug",
        Xamaster = "xamaster", Xamask = "xamask", Xasub = "xasub", Xasrc = "xasrc", Xadestroy = "xadestroy",
        Xavdetails = "xavdetails", Xavoutvoices = "xavoutvoices", Xavol = "xavol", Xavolget = "xavolget",
        Xachvol = "xachvol", Xachvolget = "xachvolget", Xafilter = "xafilter", Xafilterget = "xafilterget",
        Xaoutfilter = "xaoutfilter", Xaoutfilterget = "xaoutfilterget", Xaoutmatrix = "xaoutmatrix", Xaoutmatrixget = "xaoutmatrixget",
        Xachain = "xachain", Xafxenable = "xafxenable", Xafxdisable = "xafxdisable", Xafxstate = "xafxstate",
        Xavfxparamset = "xavfxparamset", Xavfxparamget = "xavfxparamget",
        Xasstart = "xasstart", Xasstop = "xasstop", Xassubmit = "xassubmit", Xassubmitnull = "xassubmitnull",
        Xasstate = "xasstate", Xasflush = "xasflush", Xasdisc = "xasdisc", Xasexitloop = "xasexitloop",
        Xasfreq = "xasfreq", Xasfreqget = "xasfreqget", Xassamplerate = "xassamplerate",
        Xafxmake = "xafxmake", Xafxqi = "xafxqi", Xafxreg = "xafxreg", Xafxfmt = "xafxfmt",
        Xafxinit = "xafxinit", Xafxreset = "xafxreset", Xafxlock = "xafxlock", Xafxunlock = "xafxunlock",
        Xafxcalc = "xafxcalc", Xafxproc = "xafxproc", Xafxmeterlevels = "xafxmeterlevels",
        Xafxparamset = "xafxparamset", Xafxparamget = "xafxparamget", Xahrtfset = "xahrtfset",
        Xasleep = "xasleep", Xacb = "xacb",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EngineOp { Xa, Xaqi, Xaquantum, Xaprocessor, Xareg, Xaunreg, Xastart, Xastop, Xacommit, Xaperf, Xadebug }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SimpleVoiceOp { Xamask, Xavdetails, Xavoutvoices, Xadestroy }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlOp { Xavol, Xavolget, Xachvol, Xachvolget, Xafilter, Xafilterget, Xaoutfilter, Xaoutfilterget }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MatrixOp { Xaoutmatrix, Xaoutmatrixget }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EffectOp { Xachain, Xafxenable, Xafxdisable, Xafxstate }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EffectParamOp { Xavfxparamset, Xavfxparamget }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceOp { Xasstart, Xasstop, Xassubmit, Xassubmitnull, Xasstate, Xasflush, Xasdisc, Xasexitloop, Xasfreq, Xasfreqget, Xassamplerate }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum XapoInfoOp { Xafxqi, Xafxreg }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum XapoControlOp { Xafxinit, Xafxreset, Xafxlock, Xafxunlock, Xafxcalc, Xafxproc, Xafxmeterlevels, Xafxparamset, Xafxparamget }

fn num_at(op: &Op, i: usize) -> Res<i64> { op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad) }
fn u_at(op: &Op, i: usize) -> Res<u32> { Ok(num_at(op, i)? as u32) }
fn fbits(f: f32) -> String { format!("{:08x}", f.to_bits()) }
fn bits_word(x: u32) -> String { format!("{x:08x}") }
fn hr_line(name: &str, hr: u32) -> String { format!("{name} {hr:08x}") }
fn sentinel(n: usize) -> Vec<String> { (0..n).map(|_| "c479c000".to_string()).collect() }
fn filter_sentinel() -> String { "3435973836 cccccccc cccccccc".to_string() }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Wave {
    tag: u32, ch: u32, rate: u32, bits: u32, align: u32, avg: u32, cb: u32, ext_float: bool, bad_sub: bool,
}
impl Wave {
    fn base(tag: u32, ch: u32, rate: u32, bits: u32) -> Self {
        let align = ch * bits / 8;
        Wave { tag, ch, rate, bits, align, avg: rate * align, cb: 0, ext_float: false, bad_sub: false }
    }
    fn ext(ch: u32, rate: u32, bits: u32, float: bool) -> Self {
        let mut w = Wave::base(0xfffe, ch, rate, bits);
        w.cb = 22;
        w.ext_float = float;
        w
    }
    fn line(&self) -> String {
        format!("{:04x} {} {} {} {} {} {}", self.tag, self.ch, self.rate, self.avg, self.align, self.bits, self.cb)
    }
}

fn wavefmt(s: &str) -> Option<Wave> {
    if let Some(rest) = s.strip_prefix('w') && rest.as_bytes().first().is_some_and(|c| c.is_ascii_digit()) {
        let parts: Vec<_> = rest.split('-').collect();
        if parts.len() != 7 { return None }
        let mut v = [0u32; 7];
        for (i, p) in parts.iter().enumerate() { v[i] = num(p)? as u32; }
        return Some(Wave { tag: v[0], ch: v[1], rate: v[2], bits: v[3], align: v[4], avg: v[5], cb: v[6], ext_float: false, bad_sub: false });
    }
    let mut w = match s {
        "pcm8m8" => Wave::base(1, 1, 8000, 8),
        "pcm8s44" => Wave::base(1, 2, 44100, 8),
        "pcm16m22" => Wave::base(1, 1, 22050, 16),
        "pcm16s44" => Wave::base(1, 2, 44100, 16),
        "pcm16s48" => Wave::base(1, 2, 48000, 16),
        "pcm16x8" => Wave::base(1, 8, 48000, 16),
        "float32m44" => Wave::base(3, 1, 44100, 32),
        "float32s44" => Wave::base(3, 2, 44100, 32),
        "float32m48" => Wave::base(3, 1, 48000, 32),
        "float32s48" => Wave::base(3, 2, 48000, 32),
        "extpcm16s44" => Wave::ext(2, 44100, 16, false),
        "extfloat32s44" => Wave::ext(2, 44100, 32, true),
        "badtag" => Wave::base(0x55aa, 2, 44100, 16),
        "badch0" => Wave::base(1, 0, 44100, 16),
        "badch65" => Wave::base(1, 65, 44100, 16),
        "badrate0" => Wave::base(1, 2, 0, 16),
        "badrate999" => Wave::base(1, 2, 999, 16),
        "badrate200001" => Wave::base(1, 2, 200001, 16),
        "badalign0" => { let mut x = Wave::base(1, 2, 44100, 16); x.align = 0; x }
        "badalign3" => { let mut x = Wave::base(1, 2, 44100, 16); x.align = 3; x }
        "badavg" => { let mut x = Wave::base(1, 2, 44100, 16); x.avg = 1; x }
        "badbits0" => { let mut x = Wave::base(1, 2, 44100, 16); x.bits = 0; x }
        "badbits20" => Wave::base(1, 2, 44100, 20),
        "badbits64" => Wave::base(1, 2, 44100, 64),
        "badsub" => { let mut x = Wave::ext(2, 44100, 32, true); x.bad_sub = true; x }
        "badcb" => { let mut x = Wave::ext(2, 44100, 32, true); x.cb = 0; x }
        _ => return None,
    };
    if w.tag != 0xfffe { w.ext_float = false; }
    Some(w)
}

fn valid_source_format(w: Wave) -> bool {
    if !(1..=64).contains(&w.ch) || !(1000..=200000).contains(&w.rate) { return false }
    if w.align != w.ch * w.bits / 8 || w.avg != w.rate * w.align { return false }
    match w.tag {
        1 => w.bits == 8 || w.bits == 16,
        3 => w.bits == 32,
        0xfffe => w.cb == 22 && !w.bad_sub && ((w.bits == 16 && !w.ext_float) || (w.bits == 32 && w.ext_float)),
        _ => false,
    }
}

fn valid_effect_format(w: Wave) -> bool {
    w.tag == 3 && w.bits == 32 && w.ch > 0 && w.align == w.ch * 4 && w.avg == w.rate * w.align
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Dest { Master, Slot(usize) }

#[derive(Clone, Copy, Debug)]
struct Send { dest: Dest, filter: bool, badflag: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VoiceKind { Master, Submix, Source }

#[derive(Clone, Copy, Debug)]
struct Filter { ty: u32, freq: u32, q: u32 }
impl Default for Filter {
    fn default() -> Self { Filter { ty: 4, freq: 0x3f80_0000, q: 0x3f80_0000 } }
}
impl Filter {
    fn line(&self) -> String { format!("{} {:08x} {:08x}", self.ty, self.freq, self.q) }
}

#[derive(Clone, Debug)]
struct ChainFx {
    fx: usize,
    initial: u32,
    active: u32,
    runtime_started: bool,
    pending_enable: Option<(u32, u32)>,
    pending_params: Option<(u32, Vec<u8>)>,
}

#[derive(Clone, Debug)]
struct Buffer {
    flags: u32,
    bytes: u32,
    play_begin: u32,
    play_length: u32,
    loop_begin: u32,
    loop_length: u32,
    loop_count: u32,
    ctx: u32,
}


#[derive(Clone, Debug)]
struct Voice {
    kind: VoiceKind,
    fmt: Wave,
    flags: u32,
    stage: u32,
    max_ratio: u32,
    sends: Vec<Send>,
    volume: u32,
    channel_volumes: Vec<u32>,
    own_filter: Filter,
    pending_filter: Option<(u32, Filter)>,
    out_filters: HashMap<Dest, Filter>,
    pending_out_filters: HashMap<Dest, (u32, Filter)>,
    matrices: HashMap<Dest, Vec<u32>>,
    chain: Vec<ChainFx>,
    started: bool,
    queue: Vec<Buffer>,
    flush_pending: bool,
    freq: u32,
    pending_freq: Option<(u32, u32)>,
    callback: bool,
}
impl Voice {
    fn new(kind: VoiceKind, fmt: Wave, flags: u32, stage: u32, max_ratio: u32, sends: Vec<Send>, callback: bool) -> Self {
        let channel_volumes = vec![0x3f80_0000; fmt.ch.max(1) as usize];
        let freq = if flags & NOPITCH != 0 { 0 } else { 0x3f80_0000 };
        Voice {
            kind, fmt, flags, stage, max_ratio, sends,
            volume: 0x3f80_0000, channel_volumes,
            own_filter: Filter::default(), pending_filter: None,
            out_filters: HashMap::new(), pending_out_filters: HashMap::new(), matrices: HashMap::new(),
            chain: Vec::new(), started: false, queue: Vec::new(), flush_pending: false,
            freq, pending_freq: None, callback,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FxKind { Meter, AudioReverb, Eq, Limiter, FxReverb, Echo, Hrtf }

#[derive(Clone, Debug)]
struct Fx {
    kind: FxKind,
    hrtf_custom: bool,
    params: Vec<u8>,
    locked: bool,
    lock_in: Option<Wave>,
    lock_out: Option<Wave>,
    peaks: Vec<f32>,
    rms: Vec<f32>,
}
impl Fx {
    fn new(kind: FxKind, hrtf_custom: bool) -> Self {
        let params = match kind {
            FxKind::Eq => hex_bytes("0000c8420000803f0000803f000048440000803f0000803f0000fa440000803f0000803f00401c460000803f0000803f"),
            FxKind::Limiter => hex_bytes("06000000e8030000"),
            FxKind::FxReverb | FxKind::Echo => vec![0; 8],
            _ => Vec::new(),
        };
        Fx { kind, hrtf_custom, params, locked: false, lock_in: None, lock_out: None, peaks: Vec::new(), rms: Vec::new() }
    }
}

fn hex_bytes(s: &str) -> Vec<u8> {
    if s == "-" { return Vec::new() }
    (0..s.len() / 2).filter_map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()).collect()
}
fn bytes_hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

#[derive(Default)]
struct CallbackCounts {
    engine_ps: bool,
    engine_pe: bool,
    engine_err: u32,
    voice_ps: bool,
    voice_pe: bool,
    buffer_start: u32,
    buffer_end: u32,
    loop_end: u32,
    stream_end: u32,
    voice_err: u32,
}

pub struct Xaudio2 {
    engine: bool,
    processor: u32,
    running: bool,
    registered: bool,
    committed: HashSet<u32>,
    master: Option<Voice>,
    voices: Vec<Option<Voice>>,
    fx: Vec<Option<Fx>>,
    active_sources: u32,
    total_sources: u32,
    active_submix: u32,
    total_submix: u32,
    cb: CallbackCounts,
}
impl Default for Xaudio2 {
    fn default() -> Self {
        Xaudio2 {
            engine: false, processor: 0xffff_ffff, running: false, registered: false,
            committed: HashSet::new(), master: None,
            voices: vec![None; 8], fx: vec![None; 8],
            active_sources: 0, total_sources: 0, active_submix: 0, total_submix: 0,
            cb: CallbackCounts::default(),
        }
    }
}

enum SendSpec {
    Default,
    EmptyStruct,
    List(Vec<Send>),
}

impl Xaudio2 {
    fn clear_engine_objects(&mut self) {
        self.master = None;
        self.voices.iter_mut().for_each(|v| *v = None);
        self.active_sources = 0;
        self.total_sources = 0;
        self.active_submix = 0;
        self.total_submix = 0;
        self.committed.clear();
        self.registered = false;
        self.cb = CallbackCounts::default();
    }

    fn voice_dest(&self, tok: &str) -> Option<Dest> {
        if tok == "m" { return Some(Dest::Master) }
        let body = tok.trim_prefix('v');
        let n = body.parse::<usize>().ok()?;
        (n < 8).then_some(Dest::Slot(n))
    }

    fn get_voice(&self, d: Dest) -> Option<&Voice> {
        match d {
            Dest::Master => self.master.as_ref(),
            Dest::Slot(i) => self.voices.get(i).and_then(|v| v.as_ref()),
        }
    }
    fn get_voice_mut(&mut self, d: Dest) -> Option<&mut Voice> {
        match d {
            Dest::Master => self.master.as_mut(),
            Dest::Slot(i) => self.voices.get_mut(i).and_then(|v| v.as_mut()),
        }
    }

    fn parse_sends(&self, s: &str) -> Result<SendSpec, Fail> {
        if s == "null" { return Ok(SendSpec::Default) }
        if s == "empty" { return Ok(SendSpec::EmptyStruct) }
        if s == "zero" { return Ok(SendSpec::List(Vec::new())) }
        let mut outv = Vec::new();
        for part in s.split('+') {
            let (base, filter, badflag) = match part.chars().last() {
                Some('F') => (&part[..part.len() - 1], true, false),
                Some('X') => (&part[..part.len() - 1], false, true),
                _ => (part, false, false),
            };
            let Some(dest) = self.voice_dest(base) else { return Err(Fail::Bad) };
            outv.push(Send { dest, filter, badflag });
        }
        Ok(SendSpec::List(outv))
    }

    fn validate_sends_as(&self, sender: Dest, sender_kind: VoiceKind, sender_stage: u32, sends: &[Send]) -> bool {
        if sends.is_empty() { return true }
        let mut seen = HashSet::new();
        let mut rates = HashSet::new();
        for send in sends {
            if send.badflag { return false }
            let Some(dest) = self.get_voice(send.dest) else { return false };
            if dest.kind == VoiceKind::Source || send.dest == sender { return false }
            if !seen.insert(send.dest) { return false }
            if sender_kind == VoiceKind::Submix && dest.kind == VoiceKind::Submix && sender_stage >= dest.stage { return false }
            rates.insert(dest.fmt.rate);
        }
        rates.len() == 1
    }

    fn validate_sends(&self, sender: Dest, sends: &[Send]) -> bool {
        let Some(v) = self.get_voice(sender) else { return false };
        self.validate_sends_as(sender, v.kind, v.stage, sends)
    }

    fn send_list_from_spec(&self, spec: SendSpec) -> Result<Vec<Send>, Fail> {
        match spec {
            SendSpec::Default => Ok(vec![Send { dest: Dest::Master, filter: false, badflag: false }]),
            SendSpec::EmptyStruct => Err(Fail::Bad),
            SendSpec::List(v) => Ok(v),
        }
    }

    fn operation_ready(&self, opset: u32) -> bool { opset == 0 || self.committed.contains(&opset) }

    fn source_total(&self) -> u32 { self.total_sources }
}

impl Xaudio2 {
    fn engine_op(&mut self, cmd: EngineOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            EngineOp::Xa => {
                hit(clause::XAUDIO2_ENGINE);
                let flags = u_at(op, 1)?;
                let proc = u_at(op, 2)?;
                let _version = u_at(op, 3)?;
                self.clear_engine_objects();
                self.engine = false;
                if flags & !1 != 0 {
                    out.push(format!("xa {XA_E_INVALID_CALL:08x} 0"));
                    return Ok(());
                }
                self.engine = true;
                self.processor = proc;
                self.running = true;
                out.push(format!("xa {S_OK:08x} 1"));
            }
            EngineOp::Xaqi => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                out.push("xaqi 00000000 1 00000000 1".into());
            }
            EngineOp::Xaquantum => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                out.push("xaquantum 1 100".into());
            }
            EngineOp::Xaprocessor => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                let p = self.processor;
                out.push(format!("xaprocessor {p:08x} {} {}", (p != 0) as u32, (p & p.wrapping_sub(1) == 0) as u32));
            }
            EngineOp::Xareg => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                self.registered = true;
                out.push(hr_line("xareg", S_OK));
            }
            EngineOp::Xaunreg => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                self.registered = false;
                out.push("xaunreg ok".into());
            }
            EngineOp::Xastart => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                self.running = true;
                out.push(hr_line("xastart", S_OK));
            }
            EngineOp::Xastop => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                self.running = false;
                out.push("xastop ok".into());
            }
            EngineOp::Xacommit => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                let set = u_at(op, 1)?;
                if set == INVALID_OPSET {
                    out.push(hr_line("xacommit", XA_E_INVALID_CALL));
                } else {
                    self.committed.insert(set);
                    out.push(hr_line("xacommit", S_OK));
                }
            }
            EngineOp::Xaperf => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                hit(clause::XAUDIO2_ENGINE);
                out.push(format!("xaperf {} {} {} {}", self.active_sources, self.total_sources, self.active_submix, self.active_sources));
            }
            EngineOp::Xadebug => {
                if !self.engine { out.push("noxa".into()); return Ok(()) }
                let _ = (u_at(op, 1)?, u_at(op, 2)?);
                out.push("xadebug ok".into());
            }
        }
        Ok(())
    }

    fn create_master(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_VOICE_CREATE);
        if !self.engine { out.push("noxa".into()); return Ok(()) }
        let ch = u_at(op, 1)?;
        let rate = u_at(op, 2)?;
        let flags = u_at(op, 3)?;
        let cat = u_at(op, 4)?;
        if cat > 11 {
            out.push(format!("xamaster {E_INVALIDARG:08x} 0"));
            return Ok(());
        }
        if ch > 64 || !(rate == 0 || (1000..=200000).contains(&rate)) || flags & !0x1_0000 != 0 {
            out.push(format!("xamaster {XA_E_INVALID_CALL:08x} 0"));
            return Ok(());
        }
        let ach = if ch == 0 { 2 } else { ch };
        let arate = if rate == 0 { 48000 } else { rate };
        let fmt = Wave { tag: 3, ch: ach, rate: arate, bits: 32, align: ach * 4, avg: arate * ach * 4, cb: 0, ext_float: true, bad_sub: false };
        let mut v = Voice::new(VoiceKind::Master, fmt, 0x2_0000, 0, 0x3f80_0000, Vec::new(), false);
        v.flags = 0x2_0000;
        self.master = Some(v);
        out.push(format!("xamaster {S_OK:08x} 1"));
        Ok(())
    }

    fn create_submix(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_VOICE_CREATE);
        if !self.engine { out.push("noxa".into()); return Ok(()) }
        let slot = num_at(op, 1)? as usize;
        if slot >= 8 { return Err(Fail::Bad) }
        let ch = u_at(op, 2)?;
        let rate = u_at(op, 3)?;
        let flags = u_at(op, 4)?;
        let stage = u_at(op, 5)?;
        let spec = self.parse_sends(op.tok.get(6).ok_or(Fail::Bad)?)?;
        let parsed = match spec { SendSpec::Default => vec![Send { dest: Dest::Master, filter: false, badflag: false }], SendSpec::EmptyStruct => vec![], SendSpec::List(v) => v };
        let empty_struct = matches!(self.parse_sends(op.tok.get(6).ok_or(Fail::Bad)?)?, SendSpec::EmptyStruct);
        let valid = !empty_struct
            && (1..=64).contains(&ch) && (1000..=200000).contains(&rate) && flags & !USEFILTER == 0
            && self.validate_sends_as(Dest::Slot(slot), VoiceKind::Submix, stage, &parsed);
        self.voices[slot] = None;
        if !valid {
            out.push(format!("xasub {slot} {XA_E_INVALID_CALL:08x} 0"));
            return Ok(());
        }
        let fmt = Wave { tag: 3, ch, rate, bits: 32, align: ch * 4, avg: rate * ch * 4, cb: 0, ext_float: true, bad_sub: false };
        self.voices[slot] = Some(Voice::new(VoiceKind::Submix, fmt, flags, stage, 0x3f80_0000, parsed, false));
        self.total_submix += 1;
        self.active_submix += 1;
        out.push(format!("xasub {slot} {S_OK:08x} 1"));
        Ok(())
    }

    fn create_source(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_VOICE_CREATE);
        if !self.engine { out.push("noxa".into()); return Ok(()) }
        let slot = num_at(op, 1)? as usize;
        if slot >= 8 { return Err(Fail::Bad) }
        let fmt = wavefmt(op.tok.get(2).ok_or(Fail::Bad)?).ok_or(Fail::Bad)?;
        let flags = u_at(op, 3)?;
        let ratio_bits = u_at(op, 4)?;
        let callback = match op.tok.get(5).map(String::as_str) {
            Some("cb") => true,
            Some("nocb") => false,
            _ => return Err(Fail::Bad),
        };
        let spec = self.parse_sends(op.tok.get(6).ok_or(Fail::Bad)?)?;
        let empty_struct = matches!(spec, SendSpec::EmptyStruct);
        let parsed = match spec {
            SendSpec::Default => vec![Send { dest: Dest::Master, filter: false, badflag: false }],
            SendSpec::EmptyStruct => Vec::new(),
            SendSpec::List(v) => v,
        };
        let ratio = f32::from_bits(ratio_bits);
        let valid = !empty_struct
            && valid_source_format(fmt)
            && flags & !(NOPITCH | NOPLAYTAIL | USEFILTER) == 0
            && ratio.is_finite() && ratio >= 1.0 / 1024.0 && ratio <= 1024.0
            && self.validate_sends_as(Dest::Slot(slot), VoiceKind::Source, 0, &parsed);
        self.voices[slot] = None;
        if !valid {
            out.push(format!("xasrc {slot} {XA_E_INVALID_CALL:08x} 0"));
            return Ok(());
        }
        self.voices[slot] = Some(Voice::new(VoiceKind::Source, fmt, flags, 0, ratio_bits, parsed, callback));
        self.total_sources += 1;
        out.push(format!("xasrc {slot} {S_OK:08x} 1"));
        Ok(())
    }

    fn dest_arg(&self, op: &Op, i: usize) -> Res<Dest> {
        self.voice_dest(op.tok.get(i).ok_or(Fail::Bad)?).ok_or(Fail::Bad)
    }

    fn voice_or_print(&self, op: &Op, out: &mut Vec<String>, i: usize) -> Res<Option<Dest>> {
        let d = self.dest_arg(op, i)?;
        if self.get_voice(d).is_none() {
            out.push("novoice".into());
            Ok(None)
        } else {
            Ok(Some(d))
        }
    }

    fn simple_voice_op(&mut self, cmd: SimpleVoiceOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            SimpleVoiceOp::Xamask => {
                hit(clause::XAUDIO2_VOICE_CREATE);
                if self.master.is_none() { out.push("novoice".into()); return Ok(()) }
                let ch = self.master.as_ref().map(|v| v.fmt.ch).unwrap_or(0);
                let mask = match ch { 1 => 0x4, 2 => 0x3, 4 => 0x33, 6 => 0x60f, 8 => 0x63f, _ => 0 };
                out.push(format!("xamask {S_OK:08x} {mask:08x}"));
            }
            SimpleVoiceOp::Xavdetails => {
                hit(clause::XAUDIO2_VOICE_CREATE);
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let v = self.get_voice(d).unwrap();
                out.push(format!("xavdetails {:08x} {:08x} {} {}", v.flags, v.flags, v.fmt.ch, v.fmt.rate));
            }
            SimpleVoiceOp::Xavoutvoices => {
                hit(clause::XAUDIO2_VOICE_GRAPH);
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let spec = self.parse_sends(op.tok.get(2).ok_or(Fail::Bad)?)?;
                if matches!(spec, SendSpec::EmptyStruct) {
                    out.push(hr_line("xavoutvoices", XA_E_INVALID_CALL));
                    return Ok(());
                }
                let sends = match spec {
                    SendSpec::Default => vec![Send { dest: Dest::Master, filter: false, badflag: false }],
                    SendSpec::List(v) => v,
                    SendSpec::EmptyStruct => unreachable!(),
                };
                if !self.validate_sends(d, &sends) {
                    out.push(hr_line("xavoutvoices", XA_E_INVALID_CALL));
                } else {
                    if let Some(v) = self.get_voice_mut(d) { v.sends = sends; }
                    out.push(hr_line("xavoutvoices", S_OK));
                }
            }
            SimpleVoiceOp::Xadestroy => {
                let d = self.dest_arg(op, 1)?;
                match d {
                    Dest::Master => self.master = None,
                    Dest::Slot(i) => {
                        if let Some(old) = self.voices[i].as_ref() {
                            match old.kind {
                                VoiceKind::Submix => self.active_submix = self.active_submix.saturating_sub(1),
                                VoiceKind::Source => self.total_sources = self.total_sources.saturating_sub(1),
                                VoiceKind::Master => {}
                            }
                        }
                        self.voices[i] = None;
                    }
                }
                out.push("xadestroy ok".into());
            }
        }
        Ok(())
    }

    fn control_op(&mut self, cmd: ControlOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_VOICE_CONTROL);
        match cmd {
            ControlOp::Xavol => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let bits = u_at(op, 2)?;
                let opset = u_at(op, 3)?;
                let f = f32::from_bits(bits);
                let valid = opset != INVALID_OPSET && f.is_finite() && f.abs() <= 16_777_216.0;
                if valid {
                    if let Some(v) = self.get_voice_mut(d) { v.volume = bits; }
                    out.push(hr_line("xavol", S_OK));
                } else {
                    out.push(hr_line("xavol", XA_E_INVALID_CALL));
                }
            }
            ControlOp::Xavolget => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                out.push(format!("xavolget {:08x}", self.get_voice(d).unwrap().volume));
            }
            ControlOp::Xachvol => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let n = num_at(op, 2)? as usize;
                let opset = u_at(op, 3)?;
                if op.tok.len() < 4 + n { return Err(Fail::Bad) }
                let vals = (0..n).map(|i| u_at(op, 4 + i)).collect::<Res<Vec<_>>>()?;
                let v = self.get_voice_mut(d).unwrap();
                if opset == INVALID_OPSET || n != v.fmt.ch as usize {
                    out.push(hr_line("xachvol", XA_E_INVALID_CALL));
                } else {
                    v.channel_volumes = vals;
                    out.push(hr_line("xachvol", S_OK));
                }
            }
            ControlOp::Xachvolget => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let n = num_at(op, 2)? as usize;
                let v = self.get_voice(d).unwrap();
                let vals = if n == v.fmt.ch as usize {
                    v.channel_volumes.iter().map(|x| format!("{x:08x}")).collect()
                } else {
                    sentinel(n)
                };
                out.push(format!("xachvolget {}", vals.join(" ")));
            }
            ControlOp::Xafilter | ControlOp::Xaoutfilter => {
                let own = cmd == ControlOp::Xafilter;
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let mut ai = 2;
                let dest = if own { d } else {
                    let x = self.dest_arg(op, 2)?;
                    ai = 3;
                    x
                };
                let ty = u_at(op, ai)?;
                let freq = u_at(op, ai + 1)?;
                let q = u_at(op, ai + 2)?;
                let opset = u_at(op, ai + 3)?;
                let ff = f32::from_bits(freq);
                let fq = f32::from_bits(q);
                let filter_valid = matches!(ty, 0..=5)
                    && ff.is_finite() && (0.0..=1.0).contains(&ff)
                    && fq.is_finite() && fq > 0.0 && fq <= 1.5
                    && opset != INVALID_OPSET;
                let v = self.get_voice_mut(d).unwrap();
                let permitted = if own {
                    v.flags & USEFILTER != 0
                } else {
                    v.sends.iter().any(|s| s.dest == dest && s.filter)
                };
                if filter_valid && permitted {
                    let nf = Filter { ty, freq, q };
                    if own {
                        v.pending_filter = Some((opset, nf));
                    } else {
                        v.pending_out_filters.insert(dest, (opset, nf));
                    }
                    out.push(hr_line(if own { "xafilter" } else { "xaoutfilter" }, S_OK));
                } else {
                    out.push(hr_line(if own { "xafilter" } else { "xaoutfilter" }, XA_E_INVALID_CALL));
                }
            }
            ControlOp::Xafilterget | ControlOp::Xaoutfilterget => {
                let own = cmd == ControlOp::Xafilterget;
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let v = self.get_voice(d).unwrap();
                let line = if own {
                    if v.flags & USEFILTER != 0 { format!("xafilterget {}", v.own_filter.line()) } else { format!("xafilterget {}", filter_sentinel()) }
                } else {
                    let dest = self.dest_arg(op, 2)?;
                    let permitted = v.sends.iter().any(|s| s.dest == dest && s.filter);
                    if permitted {
                        let f = v.out_filters.get(&dest).copied().unwrap_or_default();
                        format!("xaoutfilterget {}", f.line())
                    } else {
                        format!("xaoutfilterget {}", filter_sentinel())
                    }
                };
                out.push(line);
            }
        }
        Ok(())
    }

    fn parse_chain_spec(&self, s: &str) -> Result<Option<Vec<Option<usize>>>, Fail> {
        if s == "null" { return Ok(None) }
        if s == "empty" { return Ok(Some(Vec::new())) }
        let mut entries = Vec::new();
        for part in s.split('+') {
            if part == "nullfx" || part == "xafx" {
                entries.push(None);
            } else if let Some(rest) = part.strip_prefix("fx") {
                let n = rest.parse::<usize>().map_err(|_| Fail::Bad)?;
                if n >= 8 { return Err(Fail::Bad) }
                entries.push(Some(n));
            } else {
                return Err(Fail::Bad);
            }
        }
        Ok(Some(entries))
    }

    fn matrix_op(&mut self, cmd: MatrixOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_VOICE_GRAPH);
        let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
        let dest = self.dest_arg(op, 2)?;
        let sc = num_at(op, 3)? as usize;
        let dc = num_at(op, 4)? as usize;
        let Some(dest_voice) = self.get_voice(dest) else {
            if cmd == MatrixOp::Xaoutmatrix { out.push(hr_line("xaoutmatrix", XA_E_INVALID_CALL)); }
            else { out.push(format!("xaoutmatrixget {}", sentinel(sc * dc).join(" "))); }
            return Ok(());
        };
        let dest_channels = dest_voice.fmt.ch as usize;
        if cmd == MatrixOp::Xaoutmatrix {
            let opset = u_at(op, 5)?;
            let count = sc.saturating_mul(dc);
            if op.tok.len() < 6 + count { return Err(Fail::Bad) }
            let vals = (0..count).map(|i| u_at(op, 6 + i)).collect::<Res<Vec<_>>>()?;
            let source_channels = self.get_voice(d).unwrap().fmt.ch as usize;
            let valid = opset != INVALID_OPSET && sc == source_channels && dc <= dest_channels;
            if valid {
                if let Some(v) = self.get_voice_mut(d) {
                    if dc == dest_channels && count != 0 { v.matrices.insert(dest, vals); }
                    else { v.matrices.remove(&dest); }
                }
                out.push(hr_line("xaoutmatrix", S_OK));
            } else {
                out.push(hr_line("xaoutmatrix", XA_E_INVALID_CALL));
            }
        } else {
            let count = sc.saturating_mul(dc);
            let source_channels = self.get_voice(d).unwrap().fmt.ch as usize;
            if sc != source_channels || dc != dest_channels {
                out.push(format!("xaoutmatrixget {}", sentinel(count).join(" ")));
                return Ok(());
            }
            let vals = if let Some(v) = self.get_voice(d).and_then(|v| v.matrices.get(&dest)) {
                v.iter().map(|x| format!("{x:08x}")).collect::<Vec<_>>()
            } else {
                let mut vals = vec!["00000000".to_string(); count];
                for i in 0..sc.min(dc) { vals[i * dc + i] = "3f800000".into(); }
                vals
            };
            out.push(format!("xaoutmatrixget {}", vals.join(" ")));
        }
        Ok(())
    }

    fn effect_op(&mut self, cmd: EffectOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_VOICE_CONTROL);
        match cmd {
            EffectOp::Xachain => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let spec = self.parse_chain_spec(op.tok.get(2).ok_or(Fail::Bad)?)?;
                let Some(entries) = spec else {
                    if let Some(v) = self.get_voice_mut(d) { v.chain.clear(); }
                    out.push(hr_line("xachain", S_OK));
                    return Ok(());
                };
                let initial = u_at(op, 3)?;
                let outch = u_at(op, 4)?;
                let voice_channels = self.get_voice(d).unwrap().fmt.ch;
                let valid = !entries.is_empty()
                    && outch == voice_channels
                    && entries.iter().all(|e| e.is_some_and(|i| self.fx[i].is_some()));
                if valid {
                    let chain = entries.into_iter().map(|e| ChainFx {
                        fx: e.unwrap(), initial, active: 1, runtime_started: false, pending_enable: None, pending_params: None,
                    }).collect();
                    if let Some(v) = self.get_voice_mut(d) { v.chain = chain; }
                    out.push(hr_line("xachain", S_OK));
                } else {
                    out.push(hr_line("xachain", XA_E_INVALID_CALL));
                }
            }
            EffectOp::Xafxenable | EffectOp::Xafxdisable => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let idx = num_at(op, 2)? as usize;
                let opset = u_at(op, 3)?;
                let name = if cmd == EffectOp::Xafxenable { "xafxenable" } else { "xafxdisable" };
                let enable = u32::from(cmd == EffectOp::Xafxenable);
                let v = self.get_voice_mut(d).unwrap();
                if opset == INVALID_OPSET || idx >= v.chain.len() {
                    out.push(hr_line(name, XA_E_INVALID_CALL));
                } else {
                    v.chain[idx].pending_enable = Some((opset, enable));
                    out.push(hr_line(name, S_OK));
                }
            }
            EffectOp::Xafxstate => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let idx = num_at(op, 2)? as usize;
                let v = self.get_voice(d).unwrap();
                let state = v.chain.get(idx).map(|e| if e.runtime_started { e.active } else { 1 }).unwrap_or(99);
                out.push(format!("xafxstate {state}"));
            }
        }
        Ok(())
    }

    fn effect_param_op(&mut self, cmd: EffectParamOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_VOICE_CONTROL);
        let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
        let idx = num_at(op, 2)? as usize;
        match cmd {
            EffectParamOp::Xavfxparamset => {
                let hex = op.tok.get(3).ok_or(Fail::Bad)?;
                if hex != "-" && hex.len() % 2 != 0 { return Err(Fail::Bad) }
                let bytes = hex_bytes(hex);
                let opset = u_at(op, 4)?;
                let v = self.get_voice_mut(d).unwrap();
                if opset == INVALID_OPSET || idx >= v.chain.len() || bytes.is_empty() {
                    out.push(hr_line("xavfxparamset", XA_E_INVALID_CALL));
                } else {
                    v.chain[idx].pending_params = Some((opset, bytes));
                    out.push(hr_line("xavfxparamset", S_OK));
                }
            }
            EffectParamOp::Xavfxparamget => {
                let sz = num_at(op, 3)? as usize;
                if sz > 256 { return Err(Fail::Bad) }
                let v = self.get_voice(d).unwrap();
                if sz == 0 {
                    out.push(format!("xavfxparamget {XA_E_INVALID_CALL:08x} -"));
                    return Ok(());
                }
                let Some(entry) = v.chain.get(idx) else {
                    out.push(format!("xavfxparamget {XA_E_INVALID_CALL:08x} {}", "cc".repeat(sz)));
                    return Ok(());
                };
                let fxkind = self.fx[entry.fx].as_ref().map(|f| f.kind);
                let base = self.fx[entry.fx].as_ref().map_or_default(|f| f.params.clone());
                let source = if base.is_empty() { vec![0u8; 1] } else { base };
                let mut bytes = Vec::with_capacity(sz);
                while bytes.len() < sz {
                    let left = sz - bytes.len();
                    bytes.extend_from_slice(&source[..left.min(source.len())]);
                }
                let _ = fxkind;
                out.push(format!("xavfxparamget {S_OK:08x} {}", bytes_hex(&bytes)));
            }
        }
        Ok(())
    }

    fn source_op(&mut self, cmd: SourceOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_SOURCE);
        match cmd {
            SourceOp::Xasstart | SourceOp::Xasstop => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let flags = u_at(op, 2)?;
                let opset = u_at(op, 3)?;
                let start = cmd == SourceOp::Xasstart;
                let name = if start { "xasstart" } else { "xasstop" };
                let valid_flags = if start { flags == 0 } else { matches!(flags, 0 | 0x20) };
                if !valid_flags || opset == INVALID_OPSET || self.get_voice(d).unwrap().kind != VoiceKind::Source {
                    out.push(hr_line(name, XA_E_INVALID_CALL));
                    return Ok(());
                }
                let was_started = {
                    let v = self.get_voice_mut(d).unwrap();
                    let was = v.started;
                    v.started = start;
                    was
                };
                if start && !was_started { self.active_sources += 1; }
                if !start && was_started { self.active_sources = self.active_sources.saturating_sub(1); }
                out.push(hr_line(name, S_OK));
            }
            SourceOp::Xassubmitnull => {
                let Some(_d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let _which = op.tok.get(2).ok_or(Fail::Bad)?;
                out.push(hr_line("xassubmitnull", XA_E_INVALID_CALL));
            }
            SourceOp::Xassubmit => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let flags = u_at(op, 2)?;
                let bytes = u_at(op, 3)?;
                let play_begin = u_at(op, 4)?;
                let play_length = u_at(op, 5)?;
                let loop_begin = u_at(op, 6)?;
                let loop_length = u_at(op, 7)?;
                let loop_count = u_at(op, 8)?;
                let ctx = u_at(op, 9)?;
                let v = self.get_voice(d).unwrap();
                let align = v.fmt.align.max(1);
                let frames = bytes / align;
                let mut valid = v.kind == VoiceKind::Source
                    && bytes != 0 && bytes % align == 0
                    && flags & !0x40 == 0
                    && loop_count <= 255
                    && v.queue.len() < 64;
                if valid {
                    let play_end = if play_length == 0 { frames } else { play_begin.saturating_add(play_length) };
                    valid = play_begin < frames && play_end <= frames && play_end > play_begin;
                    if valid && loop_count != 0 {
                        valid = loop_begin < play_end;
                        if valid && loop_length != 0 {
                            let loop_end = loop_begin as u64 + loop_length as u64;
                            valid = loop_end <= play_end as u64 && loop_end > play_begin as u64;
                        }
                    }
                }
                if valid {
                    let b = Buffer { flags, bytes, play_begin, play_length, loop_begin, loop_length, loop_count, ctx };
                    self.get_voice_mut(d).unwrap().queue.push(b);
                    out.push(hr_line("xassubmit", S_OK));
                } else {
                    out.push(hr_line("xassubmit", XA_E_INVALID_CALL));
                }
            }
            SourceOp::Xasstate => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let flags = u_at(op, 2)?;
                if flags & !0x100 != 0 || self.get_voice(d).unwrap().kind != VoiceKind::Source {
                    out.push("xasstate 3435973836 3435973836 3435973836".into());
                    return Ok(());
                }
                let v = self.get_voice(d).unwrap();
                let ctx = v.queue.first().map(|b| b.ctx).unwrap_or(0);
                let samples = if flags & 0x100 != 0 { 3_435_973_836u64 } else { 0 };
                out.push(format!("xasstate {ctx} {} {samples}", v.queue.len()));
            }
            SourceOp::Xasflush => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                if self.get_voice(d).unwrap().kind != VoiceKind::Source {
                    out.push(hr_line("xasflush", XA_E_INVALID_CALL));
                } else {
                    self.get_voice_mut(d).unwrap().flush_pending = true;
                    out.push(hr_line("xasflush", S_OK));
                }
            }
            SourceOp::Xasdisc => {
                let Some(_d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                out.push(hr_line("xasdisc", S_OK));
            }
            SourceOp::Xasexitloop => {
                let Some(_d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let opset = u_at(op, 2)?;
                out.push(hr_line("xasexitloop", if opset == INVALID_OPSET { XA_E_INVALID_CALL } else { S_OK }));
            }
            SourceOp::Xasfreq => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let ratio = u_at(op, 2)?;
                let opset = u_at(op, 3)?;
                let v = self.get_voice_mut(d).unwrap();
                if v.flags & NOPITCH != 0 || opset == INVALID_OPSET {
                    out.push(hr_line("xasfreq", XA_E_INVALID_CALL));
                } else {
                    v.pending_freq = Some((opset, ratio));
                    out.push(hr_line("xasfreq", S_OK));
                }
            }
            SourceOp::Xasfreqget => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                out.push(format!("xasfreqget {:08x}", self.get_voice(d).unwrap().freq));
            }
            SourceOp::Xassamplerate => {
                let Some(d) = self.voice_or_print(op, out, 1)? else { return Ok(()) };
                let rate = u_at(op, 2)?;
                let v = self.get_voice_mut(d).unwrap();
                if v.kind != VoiceKind::Source || !(1000..=200000).contains(&rate) || !v.queue.is_empty() {
                    out.push(hr_line("xassamplerate", XA_E_INVALID_CALL));
                } else {
                    v.fmt.rate = rate;
                    v.fmt.avg = rate * v.fmt.align;
                    out.push(hr_line("xassamplerate", S_OK));
                }
            }
        }
        Ok(())
    }

}
impl Xaudio2 {
    fn fx_slot(&self, op: &Op, i: usize) -> Res<usize> {
        let n = num_at(op, i)? as usize;
        if n >= 8 { return Err(Fail::Bad) }
        Ok(n)
    }

    fn xapo_make(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_XAPO);
        let slot = self.fx_slot(op, 1)?;
        let kind_s = op.tok.get(2).ok_or(Fail::Bad)?.as_str();
        let init = op.tok.get(3).map(String::as_str);
        let mut hr = S_OK;
        let mut made: Option<Fx> = None;
        let kind = match kind_s {
            "meter" => Some(FxKind::Meter),
            "areverb" => Some(FxKind::AudioReverb),
            "eq" => Some(FxKind::Eq),
            "limiter" => Some(FxKind::Limiter),
            "fxreverb" => Some(FxKind::FxReverb),
            "echo" => Some(FxKind::Echo),
            "hrtf" => Some(FxKind::Hrtf),
            "meterclsid" | "areverbclsid" | "zero" => None,
            _ => return Err(Fail::Bad),
        };
        if let Some(k) = kind {
            if k == FxKind::Hrtf {
                hit(clause::XAUDIO2_HRTF);
                let mode = init.unwrap_or("null");
                let valid = matches!(mode, "null" | "natural" | "custom" | "cardioid" | "cone");
                if valid {
                    made = Some(Fx::new(k, mode == "custom"));
                } else {
                    hr = E_INVALIDARG;
                }
            } else {
                made = Some(Fx::new(k, false));
            }
        } else {
            hr = E_OUTOFMEMORY;
        }
        self.fx[slot] = None;
        if let Some(f) = made {
            self.fx[slot] = Some(f);
            out.push(format!("xafxmake {slot} {S_OK:08x} 1"));
        } else {
            out.push(format!("xafxmake {slot} {hr:08x} 0"));
        }
        Ok(())
    }

    fn xapo_info(&mut self, cmd: XapoInfoOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_XAPO);
        let slot = self.fx_slot(op, 1)?;
        let Some(f) = self.fx[slot].as_ref() else { out.push("nofx".into()); return Ok(()) };
        match cmd {
            XapoInfoOp::Xafxqi => {
                if f.kind == FxKind::Hrtf {
                    hit(clause::XAUDIO2_HRTF);
                    out.push("xafxqi 00000000 1 80004002 0 00000000 1".into());
                } else {
                    out.push("xafxqi 00000000 1 00000000 1 80004002 0".into());
                }
            }
            XapoInfoOp::Xafxreg => {
                let (flags, name) = match f.kind {
                    FxKind::Meter => (0x3f, "VolumeMeter"),
                    FxKind::AudioReverb => (0x1e, "Reverb"),
                    FxKind::Eq => (0x3f, "EQ"),
                    FxKind::Limiter => (0x3f, "Mastering Limiter"),
                    FxKind::FxReverb => (0x3f, "Reverb"),
                    FxKind::Echo => (0x3f, "Echo"),
                    FxKind::Hrtf => (0x1f, "HrtfApo"),
                };
                if f.kind == FxKind::Hrtf { hit(clause::XAUDIO2_HRTF); }
                out.push(format!("xafxreg {S_OK:08x} 1 0 {flags:08x} 1 1 1 1 {name}"));
            }
        }
        Ok(())
    }

    fn suggested_meter_wave(input: Wave, output: Wave) -> Wave {
        Wave { tag: 0xfffe, ch: output.ch, rate: input.rate, bits: 32, align: input.align, avg: input.avg, cb: 22, ext_float: true, bad_sub: false }
    }

    fn suggested_wave(input: Wave, output: Wave) -> Wave {
        Wave { tag: 0xfffe, ch: input.ch, rate: input.rate, bits: 32, align: output.align, avg: input.rate * output.align, cb: 22, ext_float: true, bad_sub: false }
    }

    fn xapo_format(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_XAPO);
        let slot = self.fx_slot(op, 1)?;
        let direction = op.tok.get(2).ok_or(Fail::Bad)?.as_str();
        let a = wavefmt(op.tok.get(3).ok_or(Fail::Bad)?).ok_or(Fail::Bad)?;
        let b = wavefmt(op.tok.get(4).ok_or(Fail::Bad)?).ok_or(Fail::Bad)?;
        let Some(f) = self.fx[slot].as_ref() else { out.push("nofx".into()); return Ok(()) };
        let (hr, suggested) = match f.kind {
            FxKind::Meter => {
                let (input, output) = (a, b);
                if valid_effect_format(input) && valid_effect_format(output) && input.ch == output.ch {
                    (S_OK, None)
                } else if direction == "in" {
                    (XA_E_FORMAT_UNSUPPORTED, Some(Self::suggested_meter_wave(input, output)))
                } else {
                    (XA_E_FORMAT_UNSUPPORTED, Some(Self::suggested_wave(input, output)))
                }
            }
            FxKind::AudioReverb => {
                if direction == "in" {
                    (E_NOTIMPL, None)
                } else {
                    let (input, output) = (a, b);
                    if input.ch == output.ch && valid_effect_format(input) && valid_effect_format(output) {
                        (S_OK, None)
                    } else {
                        (XA_E_FORMAT_UNSUPPORTED, Some(Self::suggested_wave(input, output)))
                    }
                }
            }
            FxKind::Hrtf => {
                hit(clause::XAUDIO2_HRTF);
                if direction == "in" {
                    (E_INVALIDARG, None)
                } else {
                    let (input, output) = (a, b);
                    (XA_E_FORMAT_UNSUPPORTED, Some(Self::suggested_wave(input, output)))
                }
            }
            _ => {
                let (input, output) = (a, b);
                if valid_effect_format(input) && valid_effect_format(output) && input.ch == output.ch {
                    (S_OK, None)
                } else {
                    (XA_E_FORMAT_UNSUPPORTED, Some(Self::suggested_wave(input, output)))
                }
            }
        };
        if let Some(w) = suggested {
            out.push(format!("xafxfmt {hr:08x} {}", w.line()));
        } else {
            out.push(format!("xafxfmt {hr:08x} null"));
        }
        Ok(())
    }

    fn xapo_control(&mut self, cmd: XapoControlOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_XAPO);
        let slot = self.fx_slot(op, 1)?;
        let Some(kind) = self.fx[slot].as_ref().map(|f| f.kind) else { out.push("nofx".into()); return Ok(()) };
        match cmd {
            XapoControlOp::Xafxinit => {
                let hex = op.tok.get(2).ok_or(Fail::Bad)?;
                if hex != "-" && hex.len() % 2 != 0 { return Err(Fail::Bad) }
                out.push(hr_line("xafxinit", S_OK));
            }
            XapoControlOp::Xafxreset => {
                if let Some(f) = self.fx[slot].as_mut() {
                    f.peaks.fill(0.0);
                    f.rms.fill(0.0);
                }
                out.push("xafxreset ok".into());
            }
            XapoControlOp::Xafxlock => {
                let input = wavefmt(op.tok.get(2).ok_or(Fail::Bad)?).ok_or(Fail::Bad)?;
                let output = wavefmt(op.tok.get(3).ok_or(Fail::Bad)?).ok_or(Fail::Bad)?;
                let maxframes = u_at(op, 4)?;
                let _ = maxframes;
                let valid = match kind {
                    FxKind::Meter | FxKind::Eq | FxKind::Limiter | FxKind::FxReverb => {
                        valid_effect_format(input) && valid_effect_format(output) && input.ch == output.ch
                    }
                    FxKind::AudioReverb | FxKind::Echo => true,
                    FxKind::Hrtf => input.tag == 3 && input.ch == 1 && input.rate == 48000 && output.tag == 3 && output.ch == 2 && output.rate == 48000,
                };
                if valid {
                    if let Some(f) = self.fx[slot].as_mut() {
                        f.locked = true;
                        f.lock_in = Some(input);
                        f.lock_out = Some(output);
                        f.peaks = vec![0.0; input.ch as usize];
                        f.rms = vec![0.0; input.ch as usize];
                    }
                    out.push(hr_line("xafxlock", S_OK));
                } else {
                    out.push(hr_line("xafxlock", XA_E_FORMAT_UNSUPPORTED));
                }
            }
            XapoControlOp::Xafxunlock => {
                if let Some(f) = self.fx[slot].as_mut() { f.locked = false; }
                out.push("xafxunlock ok".into());
            }
            XapoControlOp::Xafxcalc => {
                let _dir = op.tok.get(2).ok_or(Fail::Bad)?;
                let n = u_at(op, 3)?;
                out.push(format!("xafxcalc {n}"));
            }
            XapoControlOp::Xafxproc => {
                let frames = num_at(op, 2)? as usize;
                let mode = op.tok.get(3).ok_or(Fail::Bad)?.as_str();
                let enabled = num_at(op, 4)? != 0;
                if frames > 16 || !matches!(mode, "pattern" | "silent") { return Err(Fail::Bad) }
                let valid = mode == "pattern" && enabled;
                let flag = u32::from(mode == "pattern");
                let mut vals = Vec::new();
                for i in 0..8 {
                    let v = if mode == "pattern" { ((i % 5) as i32 - 2) as f32 * 0.25 } else { 0.0 };
                    vals.push(fbits(v));
                }
                out.push(format!("xafxproc {flag} {}", vals.join(" ")));
                if kind == FxKind::Meter {
                    if let Some(f) = self.fx[slot].as_mut() {
                        let channels = f.lock_in.map(|w| w.ch as usize).unwrap_or(2).max(1);
                        f.peaks = vec![0.0; channels];
                        f.rms = vec![0.0; channels];
                        if valid {
                            let total = frames * channels;
                            for frame in 0..frames {
                                for ch in 0..channels {
                                    let i = (frame * channels + ch) % total.max(1);
                                    let sample = ((i % 5) as i32 - 2) as f32 * 0.25;
                                    f.peaks[ch] = f.peaks[ch].max(sample.abs());
                                    f.rms[ch] += sample * sample;
                                }
                            }
                            for x in &mut f.rms { *x = (*x / frames.max(1) as f32).sqrt() * 0.5; }
                        }
                    }
                }
            }
            XapoControlOp::Xafxmeterlevels => {
                let n = num_at(op, 2)? as usize;
                if n > 16 { return Err(Fail::Bad) }
                let f = self.fx[slot].as_ref().unwrap();
                let mut words = Vec::new();
                for i in 0..n { words.push(fbits(f.peaks.get(i).copied().unwrap_or(0.0))); }
                for i in 0..n { words.push(fbits(f.rms.get(i).copied().unwrap_or(0.0))); }
                out.push(format!("xafxmeterlevels {}", words.join(" ")));
            }
            XapoControlOp::Xafxparamset => {
                let hex = op.tok.get(2).ok_or(Fail::Bad)?;
                if hex.len() % 2 != 0 { return Err(Fail::Bad) }
                if kind == FxKind::Hrtf { out.push("xafxparamset noparams".into()); }
                else { out.push("xafxparamset ok".into()); }
            }
            XapoControlOp::Xafxparamget => {
                let sz = num_at(op, 2)? as usize;
                if sz > 256 { return Err(Fail::Bad) }
                if kind == FxKind::Hrtf || kind == FxKind::Meter || kind == FxKind::AudioReverb {
                    out.push("xafxparamget noparams".into());
                    return Ok(());
                }
                let f = self.fx[slot].as_ref().unwrap();
                let mut bytes = Vec::with_capacity(sz);
                if !f.params.is_empty() {
                    while bytes.len() < sz { bytes.extend_from_slice(&f.params[..(sz - bytes.len()).min(f.params.len())]); }
                }
                out.push(format!("xafxparamget {}", bytes_hex(&bytes)));
            }
        }
        Ok(())
    }

    fn hrtf_op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        hit(clause::XAUDIO2_HRTF);
        let slot = self.fx_slot(op, 1)?;
        let Some(f) = self.fx[slot].as_ref() else { out.push("nofx".into()); return Ok(()) };
        if f.kind != FxKind::Hrtf {
            out.push("xahrtfset noparams".into());
            return Ok(());
        }
        let what = op.tok.get(2).ok_or(Fail::Bad)?.as_str();
        let hr = match what {
            "gain" => {
                let bits = u_at(op, 3)?;
                let gain = f32::from_bits(bits);
                if !f.hrtf_custom { E_NOT_SUPPORTED }
                else if gain.is_finite() && (-96.00001..=12.0).contains(&gain) { S_OK }
                else { E_INVALIDARG }
            }
            "env" => {
                let env = u_at(op, 3)?;
                if env <= 3 { S_OK } else { E_INVALIDARG }
            }
            "pos" => {
                let _ = (u_at(op, 3)?, u_at(op, 4)?, u_at(op, 5)?);
                S_OK
            }
            "orient" => S_OK,
            _ => return Err(Fail::Bad),
        };
        out.push(hr_line("xahrtfset", hr));
        Ok(())
    }

    fn clamp_ratio(input: u32, max_bits: u32) -> u32 {
        let x = f32::from_bits(input);
        if x.is_nan() { return input }
        let min = 1.0f32 / 1024.0;
        let max = f32::from_bits(max_bits);
        if x < min { return min.to_bits() }
        if x > max { return max_bits }
        input
    }

    fn process_pass(&mut self) {
        if !self.engine || !self.running { return }
        let committed = self.committed.clone();
        let ready = |set: u32| set == 0 || committed.contains(&set);
        if self.registered && self.master.is_some() {
            self.cb.engine_ps = true;
            self.cb.engine_pe = true;
        }
        for slot in 0..self.voices.len() {
            let Some(v) = self.voices[slot].as_mut() else { continue };
            if let Some((set, f)) = v.pending_filter.take() {
                if ready(set) { v.own_filter = f; }
                else { v.pending_filter = Some((set, f)); }
            }
            let outs: Vec<_> = v.pending_out_filters.iter().map(|(d, x)| (*d, *x)).collect();
            for (d, (set, f)) in outs {
                if ready(set) {
                    v.out_filters.insert(d, f);
                    v.pending_out_filters.remove(&d);
                }
            }
            if let Some((set, ratio)) = v.pending_freq.take() {
                if ready(set) {
                    v.freq = Self::clamp_ratio(ratio, v.max_ratio);
                } else {
                    v.pending_freq = Some((set, ratio));
                }
            }
            let mut fx_writes: Vec<(usize, Vec<u8>)> = Vec::new();
            for entry in &mut v.chain {
                if !entry.runtime_started {
                    entry.active = entry.initial;
                    entry.runtime_started = true;
                }
                if let Some((set, enabled)) = entry.pending_enable.take() {
                    if ready(set) { entry.active = enabled; }
                    else { entry.pending_enable = Some((set, enabled)); }
                }
                if let Some((set, bytes)) = entry.pending_params.take() {
                    if ready(set) {
                        fx_writes.push((entry.fx, bytes));
                    } else {
                        entry.pending_params = Some((set, bytes));
                    }
                }
            }
            for (fxi, bytes) in fx_writes {
                if let Some(f) = self.fx[fxi].as_mut() {
                    let valid = if f.kind == FxKind::Eq {
                        bytes.len() == 48 && bytes.chunks_exact(12).all(|trip| {
                            let c = f32::from_le_bytes(trip[0..4].try_into().unwrap());
                            let g = f32::from_le_bytes(trip[4..8].try_into().unwrap());
                            let q = f32::from_le_bytes(trip[8..12].try_into().unwrap());
                            (20.0..=20000.0).contains(&c) && (0.126..=7.94).contains(&g) && (1.0..=2.0).contains(&q)
                        })
                    } else {
                        bytes.len() == f.params.len()
                    };
                    if valid { f.params = bytes; }
                }
            }
            if v.callback && v.started {
                self.cb.voice_ps = true;
                self.cb.voice_pe = true;
            }
            if v.flush_pending {
                self.cb.buffer_end += v.queue.len() as u32;
                v.queue.clear();
                v.flush_pending = false;
            } else if v.started {
                let buffers = std::mem::take(&mut v.queue);
                let mut keep = Vec::new();
                for b in buffers {
                    if b.loop_count == 255 {
                        keep.push(b);
                        continue;
                    }
                    self.cb.buffer_start += 1;
                    self.cb.buffer_end += 1;
                    self.cb.loop_end += b.loop_count;
                    if b.flags & 0x40 != 0 { self.cb.stream_end += 1; }
                }
                v.queue = keep;
            }
        }
    }

    fn sleep_op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        let _ms = num_at(op, 1)?;
        self.process_pass();
        out.push("xasleep ok".into());
        Ok(())
    }

    fn callbacks_op(&self, out: &mut Vec<String>) {
        hit(clause::XAUDIO2_ENGINE);
        hit(clause::XAUDIO2_SOURCE);
        out.push(format!(
            "xacb {} {} {} {} {} {} {} {} {} {}",
            self.cb.engine_ps as u32,
            self.cb.engine_pe as u32,
            self.cb.engine_err,
            self.cb.voice_ps as u32,
            self.cb.voice_pe as u32,
            self.cb.buffer_start,
            self.cb.buffer_end,
            self.cb.loop_end,
            self.cb.stream_end,
            self.cb.voice_err,
        ));
    }
}

impl Api for Xaudio2 {
    fn op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        let Some(cmd) = op.tok.first().and_then(|w| XaOp::parse(w)) else { return Ok(false) };
        match cmd {
            XaOp::Xa => self.engine_op(EngineOp::Xa, op, out)?,
            XaOp::Xaqi => self.engine_op(EngineOp::Xaqi, op, out)?,
            XaOp::Xaquantum => self.engine_op(EngineOp::Xaquantum, op, out)?,
            XaOp::Xaprocessor => self.engine_op(EngineOp::Xaprocessor, op, out)?,
            XaOp::Xareg => self.engine_op(EngineOp::Xareg, op, out)?,
            XaOp::Xaunreg => self.engine_op(EngineOp::Xaunreg, op, out)?,
            XaOp::Xastart => self.engine_op(EngineOp::Xastart, op, out)?,
            XaOp::Xastop => self.engine_op(EngineOp::Xastop, op, out)?,
            XaOp::Xacommit => self.engine_op(EngineOp::Xacommit, op, out)?,
            XaOp::Xaperf => self.engine_op(EngineOp::Xaperf, op, out)?,
            XaOp::Xadebug => self.engine_op(EngineOp::Xadebug, op, out)?,
            XaOp::Xamaster => self.create_master(op, out)?,
            XaOp::Xasub => self.create_submix(op, out)?,
            XaOp::Xasrc => self.create_source(op, out)?,
            XaOp::Xamask => self.simple_voice_op(SimpleVoiceOp::Xamask, op, out)?,
            XaOp::Xavdetails => self.simple_voice_op(SimpleVoiceOp::Xavdetails, op, out)?,
            XaOp::Xavoutvoices => self.simple_voice_op(SimpleVoiceOp::Xavoutvoices, op, out)?,
            XaOp::Xadestroy => self.simple_voice_op(SimpleVoiceOp::Xadestroy, op, out)?,
            XaOp::Xavol => self.control_op(ControlOp::Xavol, op, out)?,
            XaOp::Xavolget => self.control_op(ControlOp::Xavolget, op, out)?,
            XaOp::Xachvol => self.control_op(ControlOp::Xachvol, op, out)?,
            XaOp::Xachvolget => self.control_op(ControlOp::Xachvolget, op, out)?,
            XaOp::Xafilter => self.control_op(ControlOp::Xafilter, op, out)?,
            XaOp::Xafilterget => self.control_op(ControlOp::Xafilterget, op, out)?,
            XaOp::Xaoutfilter => self.control_op(ControlOp::Xaoutfilter, op, out)?,
            XaOp::Xaoutfilterget => self.control_op(ControlOp::Xaoutfilterget, op, out)?,
            XaOp::Xaoutmatrix => self.matrix_op(MatrixOp::Xaoutmatrix, op, out)?,
            XaOp::Xaoutmatrixget => self.matrix_op(MatrixOp::Xaoutmatrixget, op, out)?,
            XaOp::Xachain => self.effect_op(EffectOp::Xachain, op, out)?,
            XaOp::Xafxenable => self.effect_op(EffectOp::Xafxenable, op, out)?,
            XaOp::Xafxdisable => self.effect_op(EffectOp::Xafxdisable, op, out)?,
            XaOp::Xafxstate => self.effect_op(EffectOp::Xafxstate, op, out)?,
            XaOp::Xavfxparamset => self.effect_param_op(EffectParamOp::Xavfxparamset, op, out)?,
            XaOp::Xavfxparamget => self.effect_param_op(EffectParamOp::Xavfxparamget, op, out)?,
            XaOp::Xasstart => self.source_op(SourceOp::Xasstart, op, out)?,
            XaOp::Xasstop => self.source_op(SourceOp::Xasstop, op, out)?,
            XaOp::Xassubmit => self.source_op(SourceOp::Xassubmit, op, out)?,
            XaOp::Xassubmitnull => self.source_op(SourceOp::Xassubmitnull, op, out)?,
            XaOp::Xasstate => self.source_op(SourceOp::Xasstate, op, out)?,
            XaOp::Xasflush => self.source_op(SourceOp::Xasflush, op, out)?,
            XaOp::Xasdisc => self.source_op(SourceOp::Xasdisc, op, out)?,
            XaOp::Xasexitloop => self.source_op(SourceOp::Xasexitloop, op, out)?,
            XaOp::Xasfreq => self.source_op(SourceOp::Xasfreq, op, out)?,
            XaOp::Xasfreqget => self.source_op(SourceOp::Xasfreqget, op, out)?,
            XaOp::Xassamplerate => self.source_op(SourceOp::Xassamplerate, op, out)?,
            XaOp::Xafxmake => self.xapo_make(op, out)?,
            XaOp::Xafxqi => self.xapo_info(XapoInfoOp::Xafxqi, op, out)?,
            XaOp::Xafxreg => self.xapo_info(XapoInfoOp::Xafxreg, op, out)?,
            XaOp::Xafxfmt => self.xapo_format(op, out)?,
            XaOp::Xafxinit => self.xapo_control(XapoControlOp::Xafxinit, op, out)?,
            XaOp::Xafxreset => self.xapo_control(XapoControlOp::Xafxreset, op, out)?,
            XaOp::Xafxlock => self.xapo_control(XapoControlOp::Xafxlock, op, out)?,
            XaOp::Xafxunlock => self.xapo_control(XapoControlOp::Xafxunlock, op, out)?,
            XaOp::Xafxcalc => self.xapo_control(XapoControlOp::Xafxcalc, op, out)?,
            XaOp::Xafxproc => self.xapo_control(XapoControlOp::Xafxproc, op, out)?,
            XaOp::Xafxmeterlevels => self.xapo_control(XapoControlOp::Xafxmeterlevels, op, out)?,
            XaOp::Xafxparamset => self.xapo_control(XapoControlOp::Xafxparamset, op, out)?,
            XaOp::Xafxparamget => self.xapo_control(XapoControlOp::Xafxparamget, op, out)?,
            XaOp::Xahrtfset => self.hrtf_op(op, out)?,
            XaOp::Xasleep => self.sleep_op(op, out)?,
            XaOp::Xacb => self.callbacks_op(out),
        }
        Ok(true)
    }
}
