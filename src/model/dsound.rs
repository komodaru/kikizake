//! DirectSound and DirectSoundCapture (spec/dsound.txt): device creation, buffer validation and
//! state, lock memory, notifications, the 3D parameter objects, software effects, capture buffers
//! and full duplex. The model follows runner/dsound.c's deterministic view of the measured
//! modern Windows implementation: software buffers, no registered I3DL2 reverb or capture-effect
//! objects, and no device-dependent caps or names in the output.

use super::{Api, Fail, Res};
use crate::case::{num, Op};
use crate::spec::{clause, hit};
use std::cell::RefCell;
use std::rc::Rc;

pub const E_INVALIDARG: u32 = 0x8007_0057;
pub const E_NOINTERFACE: u32 = 0x8000_4002;
pub const E_NOTIMPL: u32 = 0x8000_4001;
pub const REGDB_E_CLASSNOTREG: u32 = 0x8004_0154;
pub const DSERR_CONTROLUNAVAIL: u32 = 0x8878_001e;
pub const DSERR_INVALIDCALL: u32 = 0x8878_0032;
pub const DSERR_PRIOLEVELNEEDED: u32 = 0x8878_0046;
pub const DSERR_BADFORMAT: u32 = 0x8878_0064;
pub const DSERR_BUFFERTOOSMALL: u32 = 0x8878_00b4;
pub const DSERR_NODRIVER: u32 = 0x8878_0078;
pub const DSERR_ALREADYINITIALIZED: u32 = 0x8878_0082;
pub const DSERR_OBJECTNOTFOUND: u32 = 0x8878_1161;
pub const DSFXR_LOCSOFTWARE: u32 = 2;
pub const DSFXR_UNKNOWN: u32 = 5;

pub const PRIMARY: u32 = 0x1;
pub const STATIC: u32 = 0x2;
pub const LOCHW: u32 = 0x4;
pub const LOCSW: u32 = 0x8;
pub const CTRL3D: u32 = 0x10;
pub const CTRLFREQUENCY: u32 = 0x20;
pub const CTRLPAN: u32 = 0x40;
pub const CTRLVOLUME: u32 = 0x80;
pub const CTRLPOSNOTIFY: u32 = 0x100;
pub const CTRLFX: u32 = 0x200;
pub const STICKY: u32 = 0x4000;
pub const GLOBAL: u32 = 0x8000;
pub const POS2: u32 = 0x1_0000;
pub const MUTE3D: u32 = 0x2_0000;
pub const LOCDEFER: u32 = 0x4_0000;
pub const DSBPN_OFFSETSTOP: u32 = 0xffff_ffff;

crate::model::words! {
    /// runner/dsound.c's command words
    pub enum DsOp {
        Ds = "ds", Ds8 = "ds8", Coop = "dscoop", Caps = "dscaps", Compact = "dscompact",
        Speaker = "dsspeaker", SpeakerSet = "dsspeakerset", Init = "dsinit", Verify = "dsverify",
        Enum = "dsenum", EnumW = "dsenumw", Cenum = "dscenum", CenumW = "dscenumw", DeviceId = "dsdeviceid",
        Buf = "dsbuf", BCaps = "dsbcaps", BFmt = "dsbfmt", BSetFmt = "dsbsetfmt", BGet = "dsbget", BSet = "dsbset",
        BPlay = "dsbplay", BStop = "dsbstop", BRestore = "dsbrestore", BInit = "dsbinit", BLock = "dsblock",
        BWrite = "dsbwrite", BUnlock = "dsbunlock", BDup = "dsbdup", BNotify = "dsbnotify",
        BFx = "dsbfx", BAcquire = "dsbacquire", BFxObj = "dsbfxobj", BFxGet = "dsbfxget", BFxSet = "dsbfxset",
        BFxPreset = "dsbfxpreset", BFxGetPreset = "dsbfxgetpreset", BFxQuality = "dsbfxquality", BFxGetQuality = "dsbfxgetquality",
        L3 = "ds3l", L3Get = "ds3lget", L3Set = "ds3lset", L3All = "ds3lall", L3Commit = "ds3lcommit",
        B3 = "ds3b", B3Get = "ds3bget", B3Set = "ds3bset", B3All = "ds3ball",
        Cap = "dscap", Cap8 = "dscap8", CapCaps = "dscapcaps", CapInit = "dscapinit",
        CapBuf = "capbuf", CapBCaps = "capbcaps", CapBFmt = "capbfmt", CapBGet = "capbget", CapBStart = "capbstart",
        CapBStop = "capbstop", CapBInit = "capbinit", CapBLock = "capblock", CapBUnlock = "capbunlock",
        CapBFXStatus = "capbfxstatus", CapBFXObj = "capbfxobj", CapBFXGet = "capbfxget", CapBFXSet = "capbfxset",
        CapBFXReset = "capbfxreset", CapBFXAecStatus = "capbfxaecstatus", FullDuplex = "dsfd",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeviceOp { Ds, Ds8, Coop, Caps, Compact, Speaker, SpeakerSet, Init, Verify, Enum, EnumW, Cenum, CenumW, DeviceId, FullDuplex }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BufferSimpleOp { BCaps, BFmt, BSetFmt, BInit, BRestore }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BufferStateOp { BGet, BSet, BPlay, BStop }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BufferLockOp { BLock, BWrite, BUnlock }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DuplicateNotifyOp { BDup, BNotify }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FxOp { BFx, BAcquire, BFxObj, BFxGet, BFxSet, BFxPreset, BFxGetPreset, BFxQuality, BFxGetQuality }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThreeDOp { L3, B3, L3Get, L3Set, L3All, L3Commit }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Buffer3dOp { B3Get, B3Set, B3All }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CaptureOp { Cap, Cap8, CapCaps, CapInit, CapBuf }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CapbufOp { CapBCaps, CapBFmt, CapBGet, CapBStart, CapBStop, CapBInit }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CaplockFxOp { CapBLock, CapBUnlock, CapBFXStatus, CapBFXObj, CapBFXGet, CapBFXSet, CapBFXReset, CapBFXAecStatus }

/// one of the executor's named WAVEFORMATEX presets
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveKind {
    Pcm8m8, Pcm8s44, Pcm16m22, Pcm16s44, Pcm16s48, Float32s44, BadTag, BadAlign,
}
impl WaveKind {
    pub fn parse(s: &str) -> Option<Option<WaveKind>> {
        match s {
            "none" => Some(None),
            "pcm8m8" => Some(Some(WaveKind::Pcm8m8)),
            "pcm8s44" => Some(Some(WaveKind::Pcm8s44)),
            "pcm16m22" => Some(Some(WaveKind::Pcm16m22)),
            "pcm16s44" => Some(Some(WaveKind::Pcm16s44)),
            "pcm16s48" => Some(Some(WaveKind::Pcm16s48)),
            "float32s44" => Some(Some(WaveKind::Float32s44)),
            "badtag" => Some(Some(WaveKind::BadTag)),
            "badalign" => Some(Some(WaveKind::BadAlign)),
            _ => None,
        }
    }
    pub fn fields(self) -> (u16, u16, u32, u16, u16) {
        match self {
            WaveKind::Pcm8m8 => (1, 1, 8000, 1, 8),
            WaveKind::Pcm8s44 => (1, 2, 44100, 2, 8),
            WaveKind::Pcm16m22 => (1, 1, 22050, 2, 16),
            WaveKind::Pcm16s44 => (1, 2, 44100, 4, 16),
            WaveKind::Pcm16s48 => (1, 2, 48000, 4, 16),
            WaveKind::Float32s44 => (3, 2, 44100, 8, 32),
            WaveKind::BadTag => (0x55aa, 2, 44100, 4, 16),
            WaveKind::BadAlign => (1, 2, 44100, 3, 16),
        }
    }
    pub fn channels(self) -> u16 { self.fields().1 }
    pub fn rate(self) -> u32 { self.fields().2 }
    pub fn align(self) -> u16 { self.fields().3 }
    pub fn line(self) -> String {
        let (tag, ch, rate, align, bits) = self.fields();
        format!("{tag:04x} {ch} {rate} {} {align} {bits} 0", rate * u32::from(align))
    }
}

fn num_at(op: &Op, i: usize) -> Res<i64> { op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad) }
fn u32_at(op: &Op, i: usize) -> Res<u32> { Ok(num_at(op, i)? as u32) }
fn want_len(op: &Op, n: usize) -> Res<()> { (op.tok.len() == n).then_some(()).ok_or(Fail::Bad) }
fn slot_at(op: &Op, i: usize, n: usize) -> Res<usize> {
    let s = num_at(op, i)?;
    if (0..n as i64).contains(&s) { Ok(s as usize) } else { Err(Fail::Bad) }
}
fn hex_bytes(op: &Op, i: usize, max: usize) -> Res<Vec<u8>> {
    let t = op.tok.get(i).ok_or(Fail::Bad)?;
    let b = t.as_bytes();
    if b.len() % 2 != 0 || b.len() / 2 > max { return Err(Fail::Bad); }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    b.as_chunks::<2>().0.iter().map(|&[h, l]| digit(h).zip(digit(l)).map(|(h, l)| h << 4 | l).ok_or(Fail::Bad)).collect()
}
fn hexs(bytes: &[u8]) -> String {
    if bytes.is_empty() { return "-".into(); }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn hr(hr: u32) -> String { format!("{hr:08x}") }

/// the flag token map of runner/dsound.c
pub fn flag_token(s: &str) -> Option<u32> {
    Some(match s {
        "primary" => PRIMARY,
        "static" => STATIC,
        "lochw" => LOCHW,
        "locsw" => LOCSW,
        "ctrl3d" => CTRL3D,
        "freq" => CTRLFREQUENCY,
        "pan" => CTRLPAN,
        "vol" => CTRLVOLUME,
        "posnotify" => CTRLPOSNOTIFY,
        "fx" => CTRLFX,
        "ctrlall" => 0x1f0,
        "sticky" => 0x4000,
        "global" => 0x8000,
        "pos2" => 0x1_0000,
        "mute3d" => MUTE3D,
        "defer" => 0x4_0000,
        _ if s.starts_with('x') => u32::from_str_radix(&s[1..], 16).ok()?,
        _ => return None,
    })
}

/// a playback buffer creation request after the case tokens are read
#[derive(Clone, Copy, Debug)]
pub struct CreateAsk {
    pub bytes: u32,
    pub format: Option<WaveKind>,
    pub flags: u32,
}

/// playback CreateSoundBuffer's verdict in the measured software-device path
pub fn create_verdict(a: CreateAsk) -> Result<(), u32> {
    hit(clause::DSOUND_BUFFER_CREATE);
    if a.flags & !0x7c3ff != 0 {
        return Err(E_INVALIDARG);
    }
    if a.flags & (LOCHW | LOCSW) == LOCHW | LOCSW || a.flags & LOCDEFER != 0 && a.flags & (LOCHW | LOCSW) != 0 {
        return Err(E_INVALIDARG);
    }
    if a.flags & MUTE3D != 0 && a.flags & CTRL3D == 0 {
        return Err(E_INVALIDARG);
    }
    if a.flags & PRIMARY != 0 {
        if a.bytes != 0 || a.format.is_some() || a.flags & (STATIC | GLOBAL | CTRLFREQUENCY | CTRLPOSNOTIFY | CTRLFX) != 0 {
            return Err(E_INVALIDARG);
        }
        return Ok(());
    }
    let Some(fmt) = a.format else { return Err(E_INVALIDARG) };
    if a.bytes < 4 || a.bytes >= 0x1000_0000 {
        return Err(E_INVALIDARG);
    }
    match fmt {
        WaveKind::BadTag => return Err(E_NOTIMPL),
        WaveKind::BadAlign => return Err(E_INVALIDARG),
        _ => {}
    }
    if a.flags & LOCHW != 0 {
        return Err(E_NOTIMPL);
    }
    if a.flags & CTRL3D != 0 && (fmt.channels() != 1 || a.flags & CTRLPAN != 0) {
        return Err(E_INVALIDARG);
    }
    if a.flags & CTRLFX != 0 {
        let need = fmt.rate() * u32::from(fmt.align()) * 150 / 1000;
        if a.bytes < need {
            return Err(DSERR_BUFFERTOOSMALL);
        }
    }
    Ok(())
}

/// the named playback effects, in the class order runner/dsound.c knows
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FxKind {
    Gargle, Chorus, Flanger, Echo, Distortion, Compressor, ParamEq, I3dl2, Waves,
}
impl FxKind {
    pub fn parse(s: &str) -> Option<FxKind> {
        Some(match s {
            "gargle" => FxKind::Gargle,
            "chorus" => FxKind::Chorus,
            "flanger" => FxKind::Flanger,
            "echo" => FxKind::Echo,
            "distortion" => FxKind::Distortion,
            "compressor" => FxKind::Compressor,
            "parameq" => FxKind::ParamEq,
            "i3dl2" => FxKind::I3dl2,
            "waves" => FxKind::Waves,
            _ => return None,
        })
    }
    pub fn words(self) -> usize {
        match self {
            FxKind::Gargle => 2,
            FxKind::Chorus | FxKind::Flanger => 7,
            FxKind::Echo | FxKind::Distortion => 5,
            FxKind::Compressor => 6,
            FxKind::ParamEq => 3,
            FxKind::I3dl2 => 12,
            FxKind::Waves => 4,
        }
    }
    /// the measured defaults, as the little-endian words GetAllParameters reports
    pub fn defaults(self) -> &'static [u32] {
        match self {
            FxKind::Gargle => &[0x14, 0],
            FxKind::Chorus => &[0x4248_0000, 0x4120_0000, 0x41c8_0000, 0x3f8c_cccd, 1, 0x4180_0000, 3],
            FxKind::Flanger => &[0x4248_0000, 0x42c8_0000, 0xc248_0000, 0x3e80_0000, 1, 0x4000_0000, 2],
            FxKind::Echo => &[0x4248_0000, 0x4248_0000, 0x43fa_0000, 0x43fa_0000, 0],
            FxKind::Distortion => &[0xc190_0000, 0x4170_0000, 0x4516_0000, 0x4516_0000, 0x45fa_0000],
            FxKind::Compressor => &[0, 0x4120_0000, 0x4348_0000, 0xc1a0_0000, 0x4040_0000, 0x4080_0000],
            FxKind::ParamEq => &[0x45fa_0000, 0x4140_0000, 0],
            FxKind::I3dl2 => &[0; 12],
            FxKind::Waves => &[0, 0, 0x447a_0000, 0x3a83_126f],
        }
    }
}

fn f(word: u32) -> f32 { f32::from_bits(word) }
fn in_frange(word: u32, lo: f32, hi: f32) -> bool {
    let v = f(word);
    // The measured DMO range test admits NaN: both ordered comparisons are false.
    !(v < lo || v > hi)
}
/// Validate and apply one effect parameter block in the measured field order. The answer is
/// S_OK, S_FALSE for the parametric equalizer's center clamp, or E_INVALIDARG.
pub fn fx_set_parameters(kind: FxKind, old: &[u32], new: &[u32]) -> (u32, Vec<u32>) {
    hit(clause::DSOUND_FX_PARAMS);
    let mut outv = old.to_vec();
    if new.len() != kind.words() || old.len() != kind.words() {
        return (E_INVALIDARG, outv);
    }
    let mut status = 0;
    for i in 0..kind.words() {
        let w = new[i];
        let ok = match (kind, i) {
            (FxKind::Gargle, 0) => (1..=1000).contains(&w),
            (FxKind::Gargle, 1) => w <= 1,
            (FxKind::Chorus | FxKind::Flanger, 0) => in_frange(w, 0.0, 100.0),
            (FxKind::Chorus | FxKind::Flanger, 1) => in_frange(w, 0.0, 100.0),
            (FxKind::Chorus | FxKind::Flanger, 2) => in_frange(w, -99.0, 99.0),
            (FxKind::Chorus | FxKind::Flanger, 3) => in_frange(w, 0.0, 10.0),
            (FxKind::Chorus | FxKind::Flanger, 4) => w <= 1,
            (FxKind::Chorus, 5) => in_frange(w, 0.0, 20.0),
            (FxKind::Flanger, 5) => in_frange(w, 0.0, 4.0),
            (FxKind::Chorus | FxKind::Flanger, 6) => w <= 4,
            (FxKind::Echo, 0) => in_frange(w, 0.0, 100.0),
            (FxKind::Echo, 1) => in_frange(w, 0.0, 100.0),
            (FxKind::Echo, 2 | 3) => in_frange(w, 1.0, 2000.0),
            (FxKind::Echo, 4) => w <= 1,
            (FxKind::Distortion, 0) => in_frange(w, -60.0, 0.0),
            (FxKind::Distortion, 1) => in_frange(w, 0.0, 100.0),
            (FxKind::Distortion, _) => in_frange(w, 100.0, 8000.0),
            (FxKind::Compressor, 0) => in_frange(w, -60.0, 60.0),
            (FxKind::Compressor, 1) => in_frange(w, 0.01, 500.0),
            (FxKind::Compressor, 2) => in_frange(w, 50.0, 3000.0),
            (FxKind::Compressor, 3) => in_frange(w, -60.0, 0.0),
            (FxKind::Compressor, 4) => in_frange(w, 1.0, 100.0),
            (FxKind::Compressor, 5) => in_frange(w, 0.0, 4.0),
            (FxKind::ParamEq, 0) => in_frange(w, 80.0, 16000.0),
            (FxKind::ParamEq, 1) => in_frange(w, 1.0, 36.0),
            (FxKind::ParamEq, 2) => in_frange(w, -15.0, 15.0),
            (FxKind::Waves, 0 | 1) => in_frange(w, -96.0, 0.0),
            (FxKind::Waves, 2) => in_frange(w, 0.001, 3000.0),
            (FxKind::Waves, 3) => in_frange(w, 0.001, 0.999),
            (FxKind::I3dl2, _) => true,
            (FxKind::Gargle, 2..) => unreachable!("parameter index outside the fixed block"),
            (FxKind::Chorus | FxKind::Flanger, 7..) => unreachable!("parameter index outside the fixed block"),
            (FxKind::Echo | FxKind::Distortion, 5..) => unreachable!("parameter index outside the fixed block"),
            (FxKind::Compressor, 6..) => unreachable!("parameter index outside the fixed block"),
            (FxKind::ParamEq, 3..) => unreachable!("parameter index outside the fixed block"),
            (FxKind::Waves, 4..) => unreachable!("parameter index outside the fixed block"),
        };
        if !ok {
            return (E_INVALIDARG, outv);
        }
        let mut stored = w;
        if kind == FxKind::ParamEq && i == 0 && f(w) > 14700.0 {
            stored = 14700.0f32.to_bits();
            status = 1;
        }
        outv[i] = stored;
    }
    (status, outv)
}

/// fifteen words of DS3DLISTENER after dwSize: position, velocity, front, top, factors
pub type L3Words = [u32; 15];
/// fifteen words of DS3DBUFFER after dwSize: pos, vel, angles, cone orientation, volume, distances, mode
pub type B3Words = [u32; 15];
pub const L3_DEFAULT: L3Words = [
    0, 0, 0, 0, 0, 0, 0, 0, 0x3f80_0000, 0, 0x3f80_0000, 0,
    0x3f80_0000, 0x3f80_0000, 0x3f80_0000,
];
pub const B3_DEFAULT: B3Words = [
    0, 0, 0, 0, 0, 0, 360, 360, 0, 0, 0x3f80_0000, 0,
    0x3f80_0000, 0x4e6e_6b28, 0,
];

#[derive(Clone, Copy, Debug)]
pub struct Deferred<T> {
    pub current: T,
    pub pending: T,
}
impl<T: Copy> Deferred<T> {
    fn new(v: T) -> Self { Self { current: v, pending: v } }
    fn put(&mut self, v: T, apply: u32) {
        self.pending = v;
        if apply == 0 { self.current = v; }
    }
    fn commit(&mut self) { self.current = self.pending; }
}

fn vec3_zero(w: &[u32]) -> bool {
    w.iter().all(|&x| x == 0 || x == 0x8000_0000)
}
fn valid_lfactor(kind: &str, w: u32) -> bool {
    let v = f(w);
    match kind {
        "distance" => v.is_nan() || (v.is_finite() && v > 0.0),
        "doppler" | "rolloff" => in_frange(w, 0.0, 10.0),
        _ => false,
    }
}
fn valid_distance(w: u32) -> bool {
    let v = f(w);
    v > 0.0 || v == f32::INFINITY
}
/// whether one listener property is valid (DSOUND.THREED.LISTENER)
pub fn listener_valid(kind: &str, words: &[u32]) -> bool {
    hit(clause::DSOUND_THREED_LISTENER);
    match kind {
        "pos" | "vel" => true,
        "orient" => !vec3_zero(&words[0..3]) && !vec3_zero(&words[3..6]),
        "distance" | "doppler" | "rolloff" => valid_lfactor(kind, words[0]),
        _ => false,
    }
}
/// whether one 3D-buffer property is valid (DSOUND.THREED.BUFFER)
pub fn buffer3d_valid(kind: &str, words: &[u32]) -> bool {
    hit(clause::DSOUND_THREED_BUFFER);
    match kind {
        "pos" | "vel" => true,
        "coneorient" => !vec3_zero(&words[0..3]),
        "coneangles" => words[0] <= 360 && words[1] <= 360 && words[0] <= words[1],
        "conevol" => (words[0] as i32) >= -10000 && (words[0] as i32) <= 0,
        "mindist" | "maxdist" => valid_distance(words[0]),
        "mode" => words[0] <= 2,
        _ => false,
    }
}
#[derive(Clone, Debug)]
struct FxState {
    kind: FxKind,
    words: Vec<u32>,
}
impl FxState {
    fn new(kind: FxKind) -> Self { Self { kind, words: kind.defaults().to_vec() } }
}

#[derive(Clone, Debug)]
struct LockState {
    offset: u32,
    n1: u32,
    n2: u32,
}

#[derive(Clone, Debug)]
struct PlayBuf {
    bytes: u32,
    fmt: Option<WaveKind>,
    fmt_line: String,
    flags: u32,
    b8: bool,
    memory: Rc<RefCell<Vec<u8>>>,
    base_freq: u32,
    freq: u32,
    pan: i32,
    vol: i32,
    pos: u32,
    playing: bool,
    looping: bool,
    lock: Option<LockState>,
    effects: Vec<FxState>,
    listener: Option<Deferred<L3Words>>,
    b3: Option<Deferred<B3Words>>,
}
impl PlayBuf {
    fn new(a: CreateAsk, b8: bool) -> Self {
        let fmt = a.format;
        let rate = fmt.map_or(0, WaveKind::rate);
        let primary = a.flags & PRIMARY != 0;
        Self {
            bytes: if primary { 32768 } else { a.bytes },
            fmt,
            fmt_line: if primary {
                "0001 2 22050 44100 2 8 0".into()
            } else {
                fmt.map_or("0000 0 0 0 0 0 0".into(), WaveKind::line)
            },
            flags: a.flags,
            b8,
            memory: Rc::new(RefCell::new(vec![if primary { 0x80 } else { 0 }; if primary { 32768 } else { a.bytes as usize }])),
            base_freq: rate,
            freq: rate,
            pan: 0,
            vol: 0,
            pos: 0,
            playing: false,
            looping: false,
            lock: None,
            effects: Vec::new(),
            listener: (primary && a.flags & CTRL3D != 0).then(|| Deferred::new(L3_DEFAULT)),
            b3: (!primary && a.flags & CTRL3D != 0).then(|| Deferred::new(B3_DEFAULT)),
        }
    }
    fn align(&self) -> u32 { self.fmt.map_or(1, |f| u32::from(f.align())) }
}

#[derive(Clone, Debug)]
struct CapBuf {
    bytes: u32,
    fmt: WaveKind,
    ctrlfx: bool,
    b8: bool,
    memory: Rc<RefCell<Vec<u8>>>,
    capturing: bool,
    looping: bool,
    lock: Option<LockState>,
}

/// the DirectSound state of one case
#[derive(Debug, Default)]
pub struct Dsound {
    dev8: Option<bool>,
    coop: i64,
    bufs: Vec<Option<PlayBuf>>,
    cap8: Option<bool>,
    capbufs: Vec<Option<CapBuf>>,
}
impl Dsound {
    fn ensure(&mut self) {
        if self.bufs.is_empty() { self.bufs.resize_with(8, || None); }
        if self.capbufs.is_empty() { self.capbufs.resize_with(4, || None); }
    }
    fn reset_play_device(&mut self) {
        self.ensure();
        for b in &mut self.bufs { *b = None; }
        self.dev8 = None;
        self.coop = 0;
    }
    fn reset_cap_device(&mut self) {
        self.ensure();
        for b in &mut self.capbufs { *b = None; }
        self.cap8 = None;
    }
    fn buf(&mut self, op: &Op, i: usize, out: &mut Vec<String>) -> Res<Option<&mut PlayBuf>> {
        self.ensure();
        let s = slot_at(op, i, 8)?;
        if self.bufs[s].is_none() {
            out.push("noslot".into());
            return Ok(None);
        }
        Ok(self.bufs[s].as_mut())
    }
    fn buf8(&mut self, op: &Op, i: usize, out: &mut Vec<String>) -> Res<Option<&mut PlayBuf>> {
        let missing8 = match self.buf(op, i, out)? {
            None => return Ok(None),
            Some(b) => !b.b8,
        };
        self.ensure();
        let s = slot_at(op, i, 8)?;
        if missing8 {
            out.push("nobuf8".into());
            return Ok(None);
        }
        Ok(self.bufs[s].as_mut())
    }
    fn capbuf(&mut self, op: &Op, i: usize, out: &mut Vec<String>) -> Res<Option<&mut CapBuf>> {
        self.ensure();
        let s = slot_at(op, i, 4)?;
        if self.capbufs[s].is_none() {
            out.push("nocapbuf".into());
            return Ok(None);
        }
        Ok(self.capbufs[s].as_mut())
    }
}

fn print_words(words: &[u32]) -> String {
    words.iter().map(|w| format!(" {w:08x}")).collect()
}
fn vec_line(words: &[u32]) -> String {
    format!(" {} {} {}", format!("{:08x}", words[0]), format!("{:08x}", words[1]), format!("{:08x}", words[2]))
}
/// the executor's xorshift32 stream, low byte each step
pub fn xor_stream(seed: u32, n: usize) -> Vec<u8> {
    let mut x = if seed == 0 { 0x9e37_79b9 } else { seed };
    (0..n).map(|_| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x as u8
    }).collect()
}

/// the range Lock reports, or E_INVALIDARG
pub fn lock_range(size: u32, offset: u32, bytes: u32, flags: u32, write_cursor: u32) -> Result<(u32, u32, u32), u32> {
    hit(clause::DSOUND_BUFFER_LOCK);
    if flags & !3 != 0 {
        return Err(E_INVALIDARG);
    }
    if flags & 2 != 0 {
        if offset >= size { return Err(E_INVALIDARG); }
        return Ok((offset, size - offset, offset));
    }
    if bytes == 0 {
        return Err(E_INVALIDARG);
    }
    let at = if flags & 1 != 0 { write_cursor % size.max(1) } else { offset };
    if at >= size || bytes > size {
        return Err(E_INVALIDARG);
    }
    let n1 = (size - at).min(bytes);
    Ok((at, n1, bytes - n1))
}

/// whether a notification array is valid for a buffer of `size` with `align`-byte sample blocks
pub fn notify_valid(size: u32, align: u32, positions: &[u32]) -> bool {
    hit(clause::DSOUND_BUFFER_NOTIFY);
    let mut seen = Vec::new();
    for &p in positions {
        if p != DSBPN_OFFSETSTOP && p >= size { return false; }
        let q = if p == DSBPN_OFFSETSTOP { p } else { p / align * align };
        if seen.contains(&q) { return false; }
        seen.push(q);
    }
    true
}
impl Dsound {
    fn device_op(&mut self, cmd: DeviceOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            DeviceOp::Ds | DeviceOp::Ds8 => {
                want_len(op, 1)?;
                self.reset_play_device();
                self.dev8 = Some(cmd == DeviceOp::Ds8);
                hit(clause::DSOUND_DEVICE);
                out.push("ds 00000000".into());
            }
            DeviceOp::Coop => {
                want_len(op, 2)?;
                let level = num_at(op, 1)?;
                if self.dev8.is_none() { out.push("nodev".into()); return Ok(()); }
                hit(clause::DSOUND_DEVICE);
                let ok = (1..=4).contains(&level);
                if ok { self.coop = level; }
                out.push(format!("coop {}", hr(if ok { 0 } else { E_INVALIDARG })));
            }
            DeviceOp::Caps | DeviceOp::Compact | DeviceOp::Speaker | DeviceOp::Init => {
                want_len(op, 1)?;
                if self.dev8.is_none() { out.push("nodev".into()); return Ok(()); }
                hit(clause::DSOUND_DEVICE);
                let (word, code) = match cmd {
                    DeviceOp::Caps => ("caps", 0),
                    DeviceOp::Compact => ("compact", 0),
                    DeviceOp::Speaker => ("speaker", 0),
                    _ => ("dsinit", DSERR_ALREADYINITIALIZED),
                };
                out.push(format!("{word} {}", hr(code)));
            }
            DeviceOp::SpeakerSet => {
                want_len(op, 2)?;
                let v = u32_at(op, 1)?;
                if self.dev8.is_none() { out.push("nodev".into()); return Ok(()); }
                hit(clause::DSOUND_DEVICE);
                let ok = v <= 9 || v == 0x14_0004;
                out.push(format!("speakerset {}", hr(if ok { 0 } else { E_INVALIDARG })));
            }
            DeviceOp::Verify => {
                want_len(op, 1)?;
                if self.dev8.is_none() { out.push("nodev".into()); return Ok(()); }
                if self.dev8 != Some(true) { out.push("nods8".into()); return Ok(()); }
                hit(clause::DSOUND_DEVICE);
                out.push("verify 00000000 00000001".into());
            }
            DeviceOp::Enum | DeviceOp::EnumW | DeviceOp::Cenum | DeviceOp::CenumW => {
                want_len(op, 1)?;
                hit(clause::DSOUND_ENUM);
                let word = if matches!(cmd, DeviceOp::Enum | DeviceOp::EnumW) { "enum" } else { "cenum" };
                out.push(format!("{word} 00000000 1 1"));
            }
            DeviceOp::DeviceId => {
                want_len(op, 2)?;
                hit(clause::DSOUND_ENUM);
                let (code, changed) = match op.tok[1].as_str() {
                    "null" => (E_INVALIDARG, 0),
                    "zero" => (DSERR_NODRIVER, 0),
                    "playback" | "capture" | "voiceplayback" | "voicecapture" => (0, 1),
                    _ => return Err(Fail::Bad),
                };
                out.push(format!("deviceid {} {changed}", hr(code)));
            }
            DeviceOp::FullDuplex => {
                want_len(op, 1)?;
                hit(clause::DSOUND_FULLDUPLEX);
                out.push("fd 00000000 1 1 1".into());
                out.push(format!("fdinit {} 0 0", hr(DSERR_ALREADYINITIALIZED)));
            }
        }
        Ok(())
    }

    fn create_buffer(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        if op.tok.len() < 4 { return Err(Fail::Bad); }
        let s = slot_at(op, 1, 8)?;
        let bytesv = num_at(op, 2)?;
        if bytesv < 0 { return Err(Fail::Bad); }
        let bytes = bytesv as u32;
        let format = WaveKind::parse(&op.tok[3]).ok_or(Fail::Bad)?;
        let mut flags = 0;
        for t in &op.tok[4..] {
            flags |= flag_token(t).ok_or(Fail::Bad)?;
        }
        self.ensure();
        if self.dev8.is_none() { out.push("nodev".into()); return Ok(()); }
        self.bufs[s] = None;
        let ask = CreateAsk { bytes, format, flags };
        let verdict = create_verdict(ask);
        let code = verdict.err().unwrap_or(0);
        out.push(format!("dsbuf {s} {}", hr(code)));
        if verdict.is_ok() {
            self.bufs[s] = Some(PlayBuf::new(ask, self.dev8 == Some(true)));
        }
        Ok(())
    }

    fn buffer_simple(&mut self, cmd: BufferSimpleOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            BufferSimpleOp::BCaps => {
                want_len(op, 2)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_STATE);
                out.push(format!("bcaps 00000000 {:08x} {}", b.flags | LOCSW, b.bytes));
            }
            BufferSimpleOp::BFmt => {
                want_len(op, 2)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_STATE);
                out.push(format!("bfmt 00000000 18 {}", b.fmt_line));
            }
            BufferSimpleOp::BSetFmt => {
                want_len(op, 3)?;
                let format = WaveKind::parse(&op.tok[2]).ok_or(Fail::Bad)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_STATE);
                let primary = b.flags & PRIMARY != 0;
                let bad = matches!(format, None | Some(WaveKind::BadAlign));
                let code = if !primary { DSERR_INVALIDCALL } else if bad { E_INVALIDARG } else { 0 };
                if primary && code == 0 {
                    b.fmt_line = format.map_or_else(|| unreachable!(), WaveKind::line);
                }
                out.push(format!("bsetfmt {}", hr(code)));
            }
            BufferSimpleOp::BInit | BufferSimpleOp::BRestore => {
                want_len(op, 2)?;
                let Some(_b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_STATE);
                let (word, code) = if cmd == BufferSimpleOp::BInit { ("binit", DSERR_ALREADYINITIALIZED) } else { ("brestore", 0) };
                out.push(format!("{word} {}", hr(code)));
            }
        }
        Ok(())
    }
    fn buffer_state(&mut self, cmd: BufferStateOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            BufferStateOp::BGet => {
                want_len(op, 3)?;
                let kind = op.tok[2].as_str();
                let coop = self.coop;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_STATE);
                let primary = b.flags & PRIMARY != 0;
                match kind {
                    "freq" if primary => out.push(format!("bget freq {} 3435973836", hr(DSERR_CONTROLUNAVAIL))),
                    "pan" if primary => out.push(format!("bget pan {} 21845", hr(DSERR_CONTROLUNAVAIL))),
                    "vol" if primary => out.push(format!("bget vol {} 21845", hr(DSERR_CONTROLUNAVAIL))),
                    "freq" => out.push(format!("bget freq 00000000 {}", b.freq)),
                    "pan" => out.push(format!("bget pan 00000000 {}", b.pan)),
                    "vol" => out.push(format!("bget vol 00000000 {}", b.vol)),
                    "status" => {
                        let st = u32::from(b.playing) | if b.looping && b.playing { 4 } else { 0 };
                        out.push(format!("bget status 00000000 {st:08x}"));
                    }
                    "pos" if primary && coop == 4 => out.push(format!("bget pos 00000000 {} {}", b.pos, b.pos)),
                    "pos" if primary => out.push(format!("bget pos {} 3435973836 3435973836", hr(DSERR_PRIOLEVELNEEDED))),
                    "pos" => out.push(format!("bget pos 00000000 {} {}", b.pos, b.pos)),
                    _ => return Err(Fail::Bad),
                }
            }
            BufferStateOp::BSet => {
                want_len(op, 4)?;
                let kind = op.tok[2].as_str();
                let v = num_at(op, 3)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_STATE);
                let mut code = 0;
                let primary = b.flags & PRIMARY != 0;
                match kind {
                    "freq" if primary => code = DSERR_CONTROLUNAVAIL,
                    "pan" if primary => code = DSERR_CONTROLUNAVAIL,
                    "vol" if primary => code = DSERR_CONTROLUNAVAIL,
                    "pos" if primary => code = DSERR_INVALIDCALL,
                    "freq" => {
                        if b.flags & CTRLFREQUENCY == 0 { code = DSERR_CONTROLUNAVAIL; }
                        else if v == 0 { b.freq = b.base_freq; }
                        else if (100..=200000).contains(&v) { b.freq = v as u32; }
                        else { code = E_INVALIDARG; }
                    }
                    "pan" => {
                        if b.flags & CTRLPAN == 0 { code = DSERR_CONTROLUNAVAIL; }
                        else if (-10000..=10000).contains(&v) { b.pan = v as i32; }
                        else { code = E_INVALIDARG; }
                    }
                    "vol" => {
                        if b.flags & CTRLVOLUME == 0 { code = DSERR_CONTROLUNAVAIL; }
                        else if (-10000..=0).contains(&v) { b.vol = v as i32; }
                        else { code = E_INVALIDARG; }
                    }
                    "pos" => {
                        if v < 0 || v as u32 >= b.bytes { code = E_INVALIDARG; }
                        else { b.pos = v as u32 / b.align() * b.align(); }
                    }
                    _ => return Err(Fail::Bad),
                }
                out.push(format!("bset {kind} {}", hr(code)));
            }
            BufferStateOp::BPlay | BufferStateOp::BStop => {
                want_len(op, if cmd == BufferStateOp::BPlay { 3 } else { 2 })?;
                let flags = if cmd == BufferStateOp::BPlay { u32_at(op, 2)? } else { 0 };
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_STATE);
                if cmd == BufferStateOp::BStop {
                    b.playing = false;
                    b.looping = false;
                    out.push("bstop 00000000".into());
                } else if flags & !1 != 0 || b.flags & PRIMARY != 0 {
                    out.push(format!("bplay {}", hr(E_INVALIDARG)));
                } else {
                    b.playing = true;
                    b.looping = flags & 1 != 0;
                    out.push("bplay 00000000".into());
                }
            }
        }
        Ok(())
    }

    fn buffer_lock(&mut self, cmd: BufferLockOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            BufferLockOp::BLock => {
                want_len(op, 5)?;
                let (offset, bytes, flags) = (u32_at(op, 2)?, u32_at(op, 3)?, u32_at(op, 4)?);
                let coop = self.coop;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                if b.flags & PRIMARY != 0 && coop != 4 {
                    b.lock = None;
                    out.push(format!("block {} 0 0 ", hr(DSERR_PRIOLEVELNEEDED)));
                    return Ok(());
                }
                if b.lock.is_some() {
                    out.push(format!("block {} 0 0 ", hr(E_INVALIDARG)));
                    return Ok(());
                }
                match lock_range(b.bytes, offset, bytes, flags, b.pos) {
                    Err(code) => {
                        b.lock = None;
                        out.push(format!("block {} 0 0 ", hr(code)));
                    }
                    Ok((at, n1, n2)) => {
                        let mem = b.memory.borrow();
                        let read = |start: u32, n: u32| (0..n).map(|k| mem[(start + k) as usize]).collect::<Vec<_>>();
                        let first = read(at, n1);
                        let second = read(0, n2);
                        out.push(format!("block 00000000 {n1} {n2} {} {}", hexs(&first[..first.len().min(16)]), hexs(&second[..second.len().min(16)])));
                        drop(mem);
                        b.lock = Some(LockState { offset: at, n1, n2 });
                    }
                }
            }
            BufferLockOp::BWrite => {
                want_len(op, 3)?;
                let seed = u32_at(op, 2)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_LOCK);
                let Some(lock) = b.lock.clone() else {
                    out.push("nolock".into());
                    return Ok(());
                };
                let data = xor_stream(seed, (lock.n1 + lock.n2) as usize);
                let mut mem = b.memory.borrow_mut();
                let len = mem.len();
                for (k, &x) in data.iter().take(lock.n1 as usize).enumerate() {
                    mem[(lock.offset as usize + k) % len] = x;
                }
                for (k, &x) in data.iter().skip(lock.n1 as usize).take(lock.n2 as usize).enumerate() {
                    mem[k] = x;
                }
                drop(mem);
                out.push("bwrite".into());
            }
            BufferLockOp::BUnlock => {
                want_len(op, 2)?;
                let coop = self.coop;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_BUFFER_LOCK);
                b.lock = None;
                if b.flags & PRIMARY != 0 && coop != 4 {
                    out.push(format!("bunlock {}", hr(DSERR_PRIOLEVELNEEDED)));
                } else {
                    out.push("bunlock 00000000".into());
                }
            }
        }
        Ok(())
    }

    fn duplicate_notify(&mut self, cmd: DuplicateNotifyOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            DuplicateNotifyOp::BDup => {
                want_len(op, 3)?;
                let d = slot_at(op, 1, 8)?;
                let s = slot_at(op, 2, 8)?;
                if self.dev8.is_none() { out.push("nodev".into()); return Ok(()); }
                self.ensure();
                if self.bufs[s].is_none() {
                    out.push("noslot".into());
                    return Ok(());
                }
                hit(clause::DSOUND_BUFFER_DUPLICATE);
                let mut nb = self.bufs[s].clone().unwrap_or_else(|| unreachable!());
                nb.lock = None;
                nb.playing = false;
                nb.looping = false;
                nb.b8 = self.dev8 == Some(true);
                self.bufs[d] = Some(nb);
                out.push(format!("bdup {d} 00000000"));
            }
            DuplicateNotifyOp::BNotify => {
                let nval = num_at(op, 2)?;
                if !(0..=16).contains(&nval) || op.tok.len() != 3 + nval as usize { return Err(Fail::Bad); }
                let mut positions = Vec::new();
                for k in 0..nval { positions.push(u32_at(op, 3 + k as usize)?); }
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                if b.flags & CTRLPOSNOTIFY == 0 {
                    out.push(format!("bnotify qi {}", hr(E_NOINTERFACE)));
                    return Ok(());
                }
                let ok = notify_valid(b.bytes, b.align(), &positions);
                out.push(format!("bnotify {}", hr(if ok { 0 } else { E_INVALIDARG })));
            }
        }
        Ok(())
    }
    fn fx_ops(&mut self, cmd: FxOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            FxOp::BFx => {
                if op.tok.len() < 2 || op.tok.len() > 10 { return Err(Fail::Bad); }
                let mut kinds = Vec::new();
                for t in &op.tok[2..] { kinds.push(FxKind::parse(t).ok_or(Fail::Bad)?); }
                let Some(b) = self.buf8(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_FX);
                if kinds.is_empty() {
                    out.push(format!("bfx {}", hr(E_INVALIDARG)));
                    return Ok(());
                }
                if let Some(missing) = kinds.iter().position(|&k| k == FxKind::I3dl2) {
                    let mut results = vec![0; kinds.len()];
                    results[missing] = DSFXR_UNKNOWN;
                    let rs = results.iter().map(|r| format!(" {r}")).collect::<String>();
                    out.push(format!("bfx {}{rs}", hr(REGDB_E_CLASSNOTREG)));
                    return Ok(());
                }
                b.effects = kinds.iter().map(|&k| FxState::new(k)).collect();
                let rs = kinds.iter().map(|_| format!(" {DSFXR_LOCSOFTWARE}")).collect::<String>();
                out.push(format!("bfx 00000000{rs}"));
            }
            FxOp::BAcquire => {
                want_len(op, 4)?;
                let (flags, n) = (u32_at(op, 2)?, num_at(op, 3)?);
                if !(0..=8).contains(&n) { return Err(Fail::Bad); }
                let n = n as usize;
                let Some(b) = self.buf8(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_FX);
                let mut results = vec![0xcccc_cccc; n];
                let code = if n == 0 || flags != 0 {
                    E_INVALIDARG
                } else {
                    for (i, r) in results.iter_mut().enumerate().take(b.effects.len().min(n)) {
                        let _ = i;
                        *r = DSFXR_LOCSOFTWARE;
                    }
                    DSERR_INVALIDCALL
                };
                let rs = results.iter().map(|r| format!(" {r}")).collect::<String>();
                out.push(format!("bacquire {}{rs}", hr(code)));
            }
            FxOp::BFxObj => {
                want_len(op, 4)?;
                let index = u32_at(op, 2)?;
                let kind = FxKind::parse(&op.tok[3]).ok_or(Fail::Bad)?;
                let Some(b) = self.buf8(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_FX);
                let ok = index == 0 && b.effects.iter().any(|e| e.kind == kind);
                out.push(format!("bfxobj {}", hr(if ok { 0 } else { DSERR_OBJECTNOTFOUND })));
            }
            FxOp::BFxGet => {
                want_len(op, 3)?;
                let kind = FxKind::parse(&op.tok[2]).ok_or(Fail::Bad)?;
                let Some(b) = self.buf8(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_FX_PARAMS);
                if let Some(e) = b.effects.iter().find(|e| e.kind == kind) {
                    out.push(format!("bfxget 00000000{}", print_words(&e.words)));
                } else {
                    out.push(format!("bfxget obj {}", hr(DSERR_OBJECTNOTFOUND)));
                }
            }
            FxOp::BFxSet => {
                want_len(op, 4)?;
                let kind = FxKind::parse(&op.tok[2]).ok_or(Fail::Bad)?;
                let bytes = hex_bytes(op, 3, 64)?;
                if bytes.len() != kind.words() * 4 { return Err(Fail::Bad); }
                let new: Vec<u32> = bytes.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
                let Some(b) = self.buf8(op, 1, out)? else { return Ok(()) };
                if let Some(e) = b.effects.iter_mut().find(|e| e.kind == kind) {
                    let (code, words) = fx_set_parameters(kind, &e.words, &new);
                    e.words = words;
                    out.push(format!("bfxset {}", hr(code)));
                } else {
                    out.push(format!("bfxset obj {}", hr(DSERR_OBJECTNOTFOUND)));
                }
            }
            FxOp::BFxPreset | FxOp::BFxGetPreset | FxOp::BFxQuality | FxOp::BFxGetQuality => {
                match cmd {
                    FxOp::BFxPreset | FxOp::BFxQuality => want_len(op, 3)?,
                    _ => want_len(op, 2)?,
                }
                if matches!(cmd, FxOp::BFxPreset | FxOp::BFxQuality) { let _ = num_at(op, 2)?; }
                let Some(_b) = self.buf8(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_FX);
                let word = match cmd {
                    FxOp::BFxPreset => "bfxpreset",
                    FxOp::BFxGetPreset => "bfxgetpreset",
                    FxOp::BFxQuality => "bfxquality",
                    _ => "bfxgetquality",
                };
                out.push(format!("{word} obj {}", hr(DSERR_OBJECTNOTFOUND)));
            }
        }
        Ok(())
    }
}
fn l3_with(l: L3Words, kind: &str, vals: &[u32]) -> Option<L3Words> {
    if !listener_valid(kind, vals) { return None; }
    let mut v = l;
    match kind {
        "pos" => v[0..3].copy_from_slice(vals),
        "vel" => v[3..6].copy_from_slice(vals),
        "orient" => {
            v[6..12].copy_from_slice(vals);
            if v[11] == 0 { v[11] = 0x8000_0000; }
        }
        "distance" => v[12] = vals[0],
        "doppler" => v[13] = vals[0],
        "rolloff" => v[14] = vals[0],
        _ => return None,
    }
    Some(v)
}
fn b3_with(b: B3Words, kind: &str, vals: &[u32]) -> Option<B3Words> {
    if !buffer3d_valid(kind, vals) { return None; }
    let mut v = b;
    match kind {
        "pos" => v[0..3].copy_from_slice(vals),
        "vel" => v[3..6].copy_from_slice(vals),
        "coneangles" => v[6..8].copy_from_slice(vals),
        "coneorient" => v[8..11].copy_from_slice(vals),
        "conevol" => v[11] = vals[0],
        "mindist" => v[12] = vals[0],
        "maxdist" => v[13] = vals[0],
        "mode" => v[14] = vals[0],
        _ => return None,
    }
    Some(v)
}
fn l3_all_valid(v: &L3Words) -> bool {
    !vec3_zero(&v[6..9]) && !vec3_zero(&v[9..12])
        && valid_lfactor("distance", v[12]) && valid_lfactor("doppler", v[13]) && valid_lfactor("rolloff", v[14])
}
fn b3_all_valid(v: &B3Words) -> bool {
    v[6] <= 360 && v[7] <= 360 && v[6] <= v[7]
        && !vec3_zero(&v[8..11])
        && (v[11] as i32) >= -10000 && (v[11] as i32) <= 0
        && valid_distance(v[12]) && valid_distance(v[13]) && v[14] <= 2
}
fn float_args(op: &Op, start: usize, n: usize) -> Res<Vec<u32>> {
    (0..n).map(|k| u32_at(op, start + k)).collect()
}

impl Dsound {
    fn threed_ops(&mut self, cmd: ThreeDOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            ThreeDOp::L3 | ThreeDOp::B3 => {
                want_len(op, 2)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(if cmd == ThreeDOp::L3 { clause::DSOUND_THREED_LISTENER } else { clause::DSOUND_THREED_BUFFER });
                let has = if cmd == ThreeDOp::L3 { b.listener.is_some() } else { b.b3.is_some() };
                let word = if cmd == ThreeDOp::L3 { "ds3l" } else { "ds3b" };
                out.push(format!("{word} {}", hr(if has { 0 } else { E_NOINTERFACE })));
            }
            ThreeDOp::L3Get => {
                want_len(op, 3)?;
                let kind = op.tok[2].as_str();
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_THREED_LISTENER);
                let Some(l) = b.listener else {
                    out.push(format!("l3get obj {}", hr(E_NOINTERFACE)));
                    return Ok(());
                };
                let v = l.current;
                match kind {
                    "all" => out.push(format!("l3get all 00000000 00000040{}", print_words(&v))),
                    "pos" => out.push(format!("l3get pos 00000000{}", vec_line(&v[0..3]))),
                    "vel" => out.push(format!("l3get vel 00000000{}", vec_line(&v[3..6]))),
                    "orient" => out.push(format!("l3get orient 00000000{}{}", vec_line(&v[6..9]), vec_line(&v[9..12]))),
                    "distance" | "doppler" | "rolloff" => {
                        let i = if kind == "distance" { 12 } else if kind == "doppler" { 13 } else { 14 };
                        out.push(format!("l3get {kind} 00000000 {:08x}", v[i]));
                    }
                    _ => return Err(Fail::Bad),
                }
            }
            ThreeDOp::L3Set => {
                let kind = op.tok.get(2).ok_or(Fail::Bad)?.as_str();
                let n = match kind {
                    "pos" | "vel" => 3,
                    "orient" => 6,
                    "distance" | "doppler" | "rolloff" => 1,
                    _ => return Err(Fail::Bad),
                };
                want_len(op, 4 + n)?;
                let vals = float_args(op, 3, n)?;
                let apply = u32_at(op, 3 + n)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_THREED_LISTENER);
                if apply == 1 { hit(clause::DSOUND_THREED_DEFERRED); }
                let Some(mut l) = b.listener else {
                    out.push(format!("l3set obj {}", hr(E_NOINTERFACE)));
                    return Ok(());
                };
                let new = if apply <= 1 { l3_with(l.pending, kind, &vals) } else { None };
                if let Some(v) = new {
                    l.put(v, apply);
                    b.listener = Some(l);
                    out.push(format!("l3set {kind} 00000000"));
                } else {
                    out.push(format!("l3set {kind} {}", hr(E_INVALIDARG)));
                }
            }
            ThreeDOp::L3All => {
                want_len(op, 18)?;
                let mut vals: L3Words = [0; 15];
                for (k, v) in vals.iter_mut().enumerate() { *v = u32_at(op, 2 + k)?; }
                let apply = u32_at(op, 17)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_THREED_LISTENER);
                if apply == 1 { hit(clause::DSOUND_THREED_DEFERRED); }
                let Some(mut l) = b.listener else {
                    out.push(format!("l3all obj {}", hr(E_NOINTERFACE)));
                    return Ok(());
                };
                if apply <= 1 && l3_all_valid(&vals) {
                    let mut vals = vals;
                    if vals[11] == 0 { vals[11] = 0x8000_0000; }
                    l.put(vals, apply);
                    b.listener = Some(l);
                    out.push("l3all 00000000".into());
                } else {
                    out.push(format!("l3all {}", hr(E_INVALIDARG)));
                }
            }
            ThreeDOp::L3Commit => {
                want_len(op, 2)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_THREED_DEFERRED);
                if b.listener.is_none() {
                    out.push(format!("l3commit obj {}", hr(E_NOINTERFACE)));
                    return Ok(());
                }
                if let Some(mut l) = b.listener { l.commit(); b.listener = Some(l); }
                for other in self.bufs.iter_mut().flatten() {
                    if let Some(mut v) = other.b3 { v.commit(); other.b3 = Some(v); }
                }
                out.push("l3commit 00000000".into());
            }
        }
        Ok(())
    }
    fn buffer3d_ops(&mut self, cmd: Buffer3dOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            Buffer3dOp::B3Get => {
                want_len(op, 3)?;
                let kind = op.tok[2].as_str();
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_THREED_BUFFER);
                let Some(v) = b.b3 else {
                    out.push(format!("b3get obj {}", hr(E_NOINTERFACE)));
                    return Ok(());
                };
                let v = v.current;
                match kind {
                    "all" => out.push(format!("b3get all 00000000 00000040{}", print_words(&v))),
                    "pos" => out.push(format!("b3get pos 00000000{}", vec_line(&v[0..3]))),
                    "vel" => out.push(format!("b3get vel 00000000{}", vec_line(&v[3..6]))),
                    "coneorient" => out.push(format!("b3get coneorient 00000000{}", vec_line(&v[8..11]))),
                    "coneangles" => out.push(format!("b3get coneangles 00000000 {} {}", v[6], v[7])),
                    "conevol" => out.push(format!("b3get conevol 00000000 {}", v[11] as i32)),
                    "mindist" | "maxdist" => {
                        let i = if kind == "mindist" { 12 } else { 13 };
                        out.push(format!("b3get {kind} 00000000 {:08x}", v[i]));
                    }
                    "mode" => out.push(format!("b3get mode 00000000 {}", v[14])),
                    _ => return Err(Fail::Bad),
                }
            }
            Buffer3dOp::B3Set => {
                let kind = op.tok.get(2).ok_or(Fail::Bad)?.as_str();
                let n = match kind {
                    "pos" | "vel" | "coneorient" => 3,
                    "coneangles" => 2,
                    "conevol" | "mindist" | "maxdist" | "mode" => 1,
                    _ => return Err(Fail::Bad),
                };
                want_len(op, 4 + n)?;
                let vals = float_args(op, 3, n)?;
                let apply = u32_at(op, 3 + n)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_THREED_BUFFER);
                if apply == 1 { hit(clause::DSOUND_THREED_DEFERRED); }
                let Some(mut v) = b.b3 else {
                    out.push(format!("b3set obj {}", hr(E_NOINTERFACE)));
                    return Ok(());
                };
                let new = if apply <= 1 { b3_with(v.pending, kind, &vals) } else { None };
                if let Some(new) = new {
                    v.put(new, apply);
                    b.b3 = Some(v);
                    out.push(format!("b3set {kind} 00000000"));
                } else {
                    out.push(format!("b3set {kind} {}", hr(E_INVALIDARG)));
                }
            }
            Buffer3dOp::B3All => {
                want_len(op, 18)?;
                let mut vals: B3Words = [0; 15];
                for (k, v) in vals.iter_mut().enumerate() { *v = u32_at(op, 2 + k)?; }
                let apply = u32_at(op, 17)?;
                let Some(b) = self.buf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_THREED_BUFFER);
                if apply == 1 { hit(clause::DSOUND_THREED_DEFERRED); }
                let Some(mut v) = b.b3 else {
                    out.push(format!("b3all obj {}", hr(E_NOINTERFACE)));
                    return Ok(());
                };
                if apply <= 1 && b3_all_valid(&vals) {
                    v.put(vals, apply);
                    b.b3 = Some(v);
                    out.push("b3all 00000000".into());
                } else {
                    out.push(format!("b3all {}", hr(E_INVALIDARG)));
                }
            }
        }
        Ok(())
    }
}
/// capture-buffer creation validation in the measured path
pub fn capture_create_verdict(bytes: u32, format: Option<WaveKind>, ctrlfx: bool) -> Result<(), u32> {
    hit(clause::DSOUND_CAPTURE_BUFFER);
    let Some(fmt) = format else { return Err(E_INVALIDARG) };
    if bytes < 4 || bytes >= 0x1000_0000 {
        return Err(E_INVALIDARG);
    }
    match fmt {
        WaveKind::BadTag => return Err(DSERR_BADFORMAT),
        WaveKind::BadAlign => return Err(E_INVALIDARG),
        _ => {}
    }
    if bytes % u32::from(fmt.align()) != 0 {
        return Err(E_INVALIDARG);
    }
    if ctrlfx && bytes == 0 {
        return Err(E_INVALIDARG);
    }
    Ok(())
}

impl Dsound {
    fn capture_ops(&mut self, cmd: CaptureOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            CaptureOp::Cap | CaptureOp::Cap8 => {
                want_len(op, 1)?;
                self.reset_cap_device();
                self.cap8 = Some(cmd == CaptureOp::Cap8);
                hit(clause::DSOUND_CAPTURE);
                out.push("cap 00000000".into());
            }
            CaptureOp::CapCaps | CaptureOp::CapInit => {
                want_len(op, 1)?;
                if self.cap8.is_none() { out.push("nodev".into()); return Ok(()); }
                hit(clause::DSOUND_CAPTURE);
                if cmd == CaptureOp::CapCaps { out.push("capcaps 00000000".into()); }
                else { out.push(format!("capinit {}", hr(DSERR_ALREADYINITIALIZED))); }
            }
            CaptureOp::CapBuf => {
                if op.tok.len() < 4 { return Err(Fail::Bad); }
                let s = slot_at(op, 1, 4)?;
                let bytesv = num_at(op, 2)?;
                if bytesv < 0 { return Err(Fail::Bad); }
                let bytes = bytesv as u32;
                let format = WaveKind::parse(&op.tok[3]).ok_or(Fail::Bad)?;
                let mut ctrlfx = false;
                let mut fxcount = 0;
                for t in &op.tok[4..] {
                    match t.as_str() {
                        "fx" => ctrlfx = true,
                        "aec" | "ns" => fxcount += 1,
                        _ => return Err(Fail::Bad),
                    }
                }
                if fxcount > 2 { return Err(Fail::Bad); }
                if self.cap8.is_none() { out.push("nodev".into()); return Ok(()); }
                self.ensure();
                self.capbufs[s] = None;
                let mut verdict = capture_create_verdict(bytes, format, ctrlfx);
                if fxcount != 0 && !ctrlfx { verdict = Err(E_INVALIDARG); }
                let code = verdict.err().unwrap_or(0);
                out.push(format!("capbuf {s} {}", hr(code)));
                if verdict.is_ok() {
                    self.capbufs[s] = Some(CapBuf {
                        bytes,
                        fmt: format.unwrap_or(WaveKind::Pcm16s44),
                        ctrlfx,
                        b8: self.cap8 == Some(true),
                        memory: Rc::new(RefCell::new(vec![0; bytes as usize])),
                        capturing: false,
                        looping: false,
                        lock: None,
                    });
                }
            }
        }
        Ok(())
    }

    fn capbuf_ops(&mut self, cmd: CapbufOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            CapbufOp::CapBCaps => {
                want_len(op, 2)?;
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_BUFFER);
                out.push(format!("capbcaps 00000000 {:08x} {} 0", if b.ctrlfx { CTRLFX } else { 0 }, b.bytes));
            }
            CapbufOp::CapBFmt => {
                want_len(op, 2)?;
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_BUFFER);
                out.push(format!("capbfmt 00000000 18 {}", b.fmt.line()));
            }
            CapbufOp::CapBGet => {
                want_len(op, 3)?;
                let kind = op.tok[2].as_str();
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_BUFFER);
                match kind {
                    "status" => {
                        let st = u32::from(b.capturing) | if b.looping && b.capturing { 2 } else { 0 };
                        out.push(format!("capbget status 00000000 {st:08x}"));
                    }
                    "pos" => out.push("capbget pos 00000000 0 0".into()),
                    _ => return Err(Fail::Bad),
                }
            }
            CapbufOp::CapBStart | CapbufOp::CapBStop => {
                want_len(op, if cmd == CapbufOp::CapBStart { 3 } else { 2 })?;
                let flags = if cmd == CapbufOp::CapBStart { u32_at(op, 2)? } else { 0 };
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_BUFFER);
                if cmd == CapbufOp::CapBStop {
                    b.capturing = false;
                    b.looping = false;
                    out.push("capbstop 00000000".into());
                } else if flags & !1 != 0 {
                    out.push(format!("capbstart {}", hr(E_INVALIDARG)));
                } else {
                    b.capturing = true;
                    b.looping = flags & 1 != 0;
                    out.push("capbstart 00000000".into());
                }
            }
            CapbufOp::CapBInit => {
                want_len(op, 2)?;
                let Some(_b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_BUFFER);
                out.push(format!("capbinit {}", hr(DSERR_ALREADYINITIALIZED)));
            }
        }
        Ok(())
    }
    fn caplock_fx_ops(&mut self, cmd: CaplockFxOp, op: &Op, out: &mut Vec<String>) -> Res<()> {
        match cmd {
            CaplockFxOp::CapBLock => {
                want_len(op, 5)?;
                let (offset, bytes, flags) = (u32_at(op, 2)?, u32_at(op, 3)?, u32_at(op, 4)?);
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_BUFFER);
                let verdict = if flags & !1 != 0 {
                    Err(E_INVALIDARG)
                } else if flags & 1 != 0 {
                    if offset >= b.bytes { Err(E_INVALIDARG) } else { Ok((offset, b.bytes - offset, offset)) }
                } else {
                    lock_range(b.bytes, offset, bytes, 0, 0)
                };
                match verdict {
                    Err(code) => {
                        b.lock = None;
                        out.push(format!("capblock {} 0 0 ", hr(code)));
                    }
                    Ok((at, n1, n2)) => {
                        let mem = b.memory.borrow();
                        let read = |start: u32, n: u32| (0..n).map(|k| mem[(start + k) as usize]).collect::<Vec<_>>();
                        let first = read(at, n1);
                        let second = read(0, n2);
                        out.push(format!("capblock 00000000 {n1} {n2} {} {}", hexs(&first[..first.len().min(16)]), hexs(&second[..second.len().min(16)])));
                        drop(mem);
                        b.lock = Some(LockState { offset: at, n1, n2 });
                    }
                }
            }
            CaplockFxOp::CapBUnlock => {
                want_len(op, 2)?;
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_BUFFER);
                b.lock = None;
                out.push("capbunlock 00000000".into());
            }
            CaplockFxOp::CapBFXStatus => {
                want_len(op, 3)?;
                let n = num_at(op, 2)?;
                if !(0..=4).contains(&n) { return Err(Fail::Bad); }
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_FX);
                if !b.b8 {
                    out.push("nocapbuf8".into());
                    return Ok(());
                }
                let rs = (0..n).map(|_| " cccccccc").collect::<String>();
                out.push(format!("capbfxstatus {}{rs}", hr(E_INVALIDARG)));
            }
            CaplockFxOp::CapBFXObj | CaplockFxOp::CapBFXGet | CaplockFxOp::CapBFXReset | CaplockFxOp::CapBFXAecStatus => {
                match cmd {
                    CaplockFxOp::CapBFXObj => want_len(op, 4)?,
                    CaplockFxOp::CapBFXGet | CaplockFxOp::CapBFXReset => want_len(op, 3)?,
                    _ => want_len(op, 2)?,
                }
                if matches!(cmd, CaplockFxOp::CapBFXObj) { let _ = u32_at(op, 2)?; }
                if matches!(cmd, CaplockFxOp::CapBFXObj | CaplockFxOp::CapBFXGet | CaplockFxOp::CapBFXReset) {
                    let i = if cmd == CaplockFxOp::CapBFXObj { 3 } else { 2 };
                    if !matches!(op.tok[i].as_str(), "aec" | "ns") { return Err(Fail::Bad); }
                }
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_FX);
                if !b.b8 {
                    if matches!(cmd, CaplockFxOp::CapBFXObj | CaplockFxOp::CapBFXStatus) {
                        out.push("nocapbuf8".into());
                    } else {
                        let word = match cmd {
                            CaplockFxOp::CapBFXGet => "capbfxget",
                            CaplockFxOp::CapBFXReset => "capbfxreset",
                            _ => "capbfxaecstatus",
                        };
                        out.push(format!("{word} obj {}", hr(E_INVALIDARG)));
                    }
                    return Ok(());
                }
                let word = match cmd {
                    CaplockFxOp::CapBFXObj => "capbfxobj",
                    CaplockFxOp::CapBFXGet => "capbfxget",
                    CaplockFxOp::CapBFXReset => "capbfxreset",
                    _ => "capbfxaecstatus",
                };
                if cmd == CaplockFxOp::CapBFXObj {
                    out.push(format!("{word} {}", hr(DSERR_OBJECTNOTFOUND)));
                } else {
                    out.push(format!("{word} obj {}", hr(DSERR_OBJECTNOTFOUND)));
                }
            }
            CaplockFxOp::CapBFXSet => {
                want_len(op, 4)?;
                let aec = match op.tok[2].as_str() {
                    "aec" => true,
                    "ns" => false,
                    _ => return Err(Fail::Bad),
                };
                let bytes = hex_bytes(op, 3, 16)?;
                if bytes.len() != if aec { 12 } else { 4 } { return Err(Fail::Bad); }
                let Some(b) = self.capbuf(op, 1, out)? else { return Ok(()) };
                hit(clause::DSOUND_CAPTURE_FX);
                if !b.b8 {
                    out.push(format!("capbfxset obj {}", hr(E_INVALIDARG)));
                } else {
                    out.push(format!("capbfxset obj {}", hr(DSERR_OBJECTNOTFOUND)));
                }
            }
        }
        Ok(())
    }
}

impl Api for Dsound {
    fn op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        self.ensure();
        let Some(cmd) = op.tok.first().and_then(|w| DsOp::parse(w)) else { return Ok(false) };
        match cmd {
            DsOp::Ds => self.device_op(DeviceOp::Ds, op, out)?,
            DsOp::Ds8 => self.device_op(DeviceOp::Ds8, op, out)?,
            DsOp::Coop => self.device_op(DeviceOp::Coop, op, out)?,
            DsOp::Caps => self.device_op(DeviceOp::Caps, op, out)?,
            DsOp::Compact => self.device_op(DeviceOp::Compact, op, out)?,
            DsOp::Speaker => self.device_op(DeviceOp::Speaker, op, out)?,
            DsOp::SpeakerSet => self.device_op(DeviceOp::SpeakerSet, op, out)?,
            DsOp::Init => self.device_op(DeviceOp::Init, op, out)?,
            DsOp::Verify => self.device_op(DeviceOp::Verify, op, out)?,
            DsOp::Enum => self.device_op(DeviceOp::Enum, op, out)?,
            DsOp::EnumW => self.device_op(DeviceOp::EnumW, op, out)?,
            DsOp::Cenum => self.device_op(DeviceOp::Cenum, op, out)?,
            DsOp::CenumW => self.device_op(DeviceOp::CenumW, op, out)?,
            DsOp::DeviceId => self.device_op(DeviceOp::DeviceId, op, out)?,
            DsOp::FullDuplex => self.device_op(DeviceOp::FullDuplex, op, out)?,
            DsOp::Buf => self.create_buffer(op, out)?,
            DsOp::BCaps => self.buffer_simple(BufferSimpleOp::BCaps, op, out)?,
            DsOp::BFmt => self.buffer_simple(BufferSimpleOp::BFmt, op, out)?,
            DsOp::BSetFmt => self.buffer_simple(BufferSimpleOp::BSetFmt, op, out)?,
            DsOp::BInit => self.buffer_simple(BufferSimpleOp::BInit, op, out)?,
            DsOp::BRestore => self.buffer_simple(BufferSimpleOp::BRestore, op, out)?,
            DsOp::BGet => self.buffer_state(BufferStateOp::BGet, op, out)?,
            DsOp::BSet => self.buffer_state(BufferStateOp::BSet, op, out)?,
            DsOp::BPlay => self.buffer_state(BufferStateOp::BPlay, op, out)?,
            DsOp::BStop => self.buffer_state(BufferStateOp::BStop, op, out)?,
            DsOp::BLock => self.buffer_lock(BufferLockOp::BLock, op, out)?,
            DsOp::BWrite => self.buffer_lock(BufferLockOp::BWrite, op, out)?,
            DsOp::BUnlock => self.buffer_lock(BufferLockOp::BUnlock, op, out)?,
            DsOp::BDup => self.duplicate_notify(DuplicateNotifyOp::BDup, op, out)?,
            DsOp::BNotify => self.duplicate_notify(DuplicateNotifyOp::BNotify, op, out)?,
            DsOp::BFx => self.fx_ops(FxOp::BFx, op, out)?,
            DsOp::BAcquire => self.fx_ops(FxOp::BAcquire, op, out)?,
            DsOp::BFxObj => self.fx_ops(FxOp::BFxObj, op, out)?,
            DsOp::BFxGet => self.fx_ops(FxOp::BFxGet, op, out)?,
            DsOp::BFxSet => self.fx_ops(FxOp::BFxSet, op, out)?,
            DsOp::BFxPreset => self.fx_ops(FxOp::BFxPreset, op, out)?,
            DsOp::BFxGetPreset => self.fx_ops(FxOp::BFxGetPreset, op, out)?,
            DsOp::BFxQuality => self.fx_ops(FxOp::BFxQuality, op, out)?,
            DsOp::BFxGetQuality => self.fx_ops(FxOp::BFxGetQuality, op, out)?,
            DsOp::L3 => self.threed_ops(ThreeDOp::L3, op, out)?,
            DsOp::B3 => self.threed_ops(ThreeDOp::B3, op, out)?,
            DsOp::L3Get => self.threed_ops(ThreeDOp::L3Get, op, out)?,
            DsOp::L3Set => self.threed_ops(ThreeDOp::L3Set, op, out)?,
            DsOp::L3All => self.threed_ops(ThreeDOp::L3All, op, out)?,
            DsOp::L3Commit => self.threed_ops(ThreeDOp::L3Commit, op, out)?,
            DsOp::B3Get => self.buffer3d_ops(Buffer3dOp::B3Get, op, out)?,
            DsOp::B3Set => self.buffer3d_ops(Buffer3dOp::B3Set, op, out)?,
            DsOp::B3All => self.buffer3d_ops(Buffer3dOp::B3All, op, out)?,
            DsOp::Cap => self.capture_ops(CaptureOp::Cap, op, out)?,
            DsOp::Cap8 => self.capture_ops(CaptureOp::Cap8, op, out)?,
            DsOp::CapCaps => self.capture_ops(CaptureOp::CapCaps, op, out)?,
            DsOp::CapInit => self.capture_ops(CaptureOp::CapInit, op, out)?,
            DsOp::CapBuf => self.capture_ops(CaptureOp::CapBuf, op, out)?,
            DsOp::CapBCaps => self.capbuf_ops(CapbufOp::CapBCaps, op, out)?,
            DsOp::CapBFmt => self.capbuf_ops(CapbufOp::CapBFmt, op, out)?,
            DsOp::CapBGet => self.capbuf_ops(CapbufOp::CapBGet, op, out)?,
            DsOp::CapBStart => self.capbuf_ops(CapbufOp::CapBStart, op, out)?,
            DsOp::CapBStop => self.capbuf_ops(CapbufOp::CapBStop, op, out)?,
            DsOp::CapBInit => self.capbuf_ops(CapbufOp::CapBInit, op, out)?,
            DsOp::CapBLock => self.caplock_fx_ops(CaplockFxOp::CapBLock, op, out)?,
            DsOp::CapBUnlock => self.caplock_fx_ops(CaplockFxOp::CapBUnlock, op, out)?,
            DsOp::CapBFXStatus => self.caplock_fx_ops(CaplockFxOp::CapBFXStatus, op, out)?,
            DsOp::CapBFXObj => self.caplock_fx_ops(CaplockFxOp::CapBFXObj, op, out)?,
            DsOp::CapBFXGet => self.caplock_fx_ops(CaplockFxOp::CapBFXGet, op, out)?,
            DsOp::CapBFXSet => self.caplock_fx_ops(CaplockFxOp::CapBFXSet, op, out)?,
            DsOp::CapBFXReset => self.caplock_fx_ops(CaplockFxOp::CapBFXReset, op, out)?,
            DsOp::CapBFXAecStatus => self.caplock_fx_ops(CaplockFxOp::CapBFXAecStatus, op, out)?,
        }
        Ok(true)
    }
}
