//! Properties of the DirectSound model (src/model/dsound.rs), exhaustive over the finite
//! validation lattices named in spec/laws.txt and exact on the measured fixed tables.

use kikizake::case::parse_cases;
use kikizake::model::dsound::*;
use kikizake::model::{run_case, Fail};

fn try_run(text: &str) -> Result<Vec<String>, Fail> {
    run_case(&parse_cases(&format!("case p\n{text}end\n"))[0])
}
fn run(text: &str) -> Vec<String> {
    try_run(text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}
fn strings(lines: &[&str]) -> Vec<String> { lines.iter().map(|s| s.to_string()).collect() }

/// the fixed device, enumeration, capture-device and full-duplex answers of the measured table
#[test]
fn device_enum_capture_and_fullduplex_follow_the_measured_fixed_tables() {
    assert_eq!(run("ds\ndsinit\n"), strings(&["ds 00000000", "dsinit 88780082"]));
    assert_eq!(run("ds8\ndsinit\ndsverify\n"), strings(&["ds 00000000", "dsinit 88780082", "verify 00000000 00000001"]));

    let mut coop = String::from("ds8\n");
    for level in [0, 1, 2, 3, 4, 5, 0xffffffffu32] {
        coop += &format!("dscoop {level}\n");
    }
    assert_eq!(
        run(&coop),
        strings(&["ds 00000000", "coop 80070057", "coop 00000000", "coop 00000000", "coop 00000000", "coop 00000000", "coop 80070057", "coop 80070057"]),
    );

    assert_eq!(
        run("dsenum\ndsenumw\ndscenum\ndscenumw\ndsdeviceid null\ndsdeviceid zero\ndsdeviceid playback\ndsdeviceid capture\ndsdeviceid voiceplayback\ndsdeviceid voicecapture\n"),
        strings(&[
            "enum 00000000 1 1", "enum 00000000 1 1", "cenum 00000000 1 1", "cenum 00000000 1 1",
            "deviceid 80070057 0", "deviceid 88780078 0", "deviceid 00000000 1", "deviceid 00000000 1",
            "deviceid 00000000 1", "deviceid 00000000 1",
        ]),
    );
    assert_eq!(
        run("dscap\ndscapinit\ndscapcaps\ndscap8\ndscapinit\ndscapcaps\n"),
        strings(&["cap 00000000", "capinit 88780082", "capcaps 00000000", "cap 00000000", "capinit 88780082", "capcaps 00000000"]),
    );
    assert_eq!(run("dsfd\n"), strings(&["fd 00000000 1 1 1", "fdinit 88780082 0 0"]));
}

fn playback_table(a: CreateAsk) -> Result<(), u32> {
    if a.flags & !0x7c3ff != 0 { return Err(E_INVALIDARG); }
    let locs = a.flags & (LOCHW | LOCSW);
    if locs == LOCHW | LOCSW || a.flags & LOCDEFER != 0 && locs != 0 { return Err(E_INVALIDARG); }
    if a.flags & MUTE3D != 0 && a.flags & CTRL3D == 0 { return Err(E_INVALIDARG); }
    if a.flags & PRIMARY != 0 {
        if a.bytes != 0 || a.format.is_some() || a.flags & (STATIC | GLOBAL | CTRLFREQUENCY | CTRLPOSNOTIFY | CTRLFX) != 0 {
            return Err(E_INVALIDARG);
        }
        return Ok(());
    }
    let Some(fmt) = a.format else { return Err(E_INVALIDARG) };
    if !(4..0x1000_0000).contains(&a.bytes) { return Err(E_INVALIDARG); }
    match fmt {
        WaveKind::BadTag => return Err(E_NOTIMPL),
        WaveKind::BadAlign => return Err(E_INVALIDARG),
        _ => {}
    }
    if a.flags & LOCHW != 0 { return Err(E_NOTIMPL); }
    if a.flags & CTRL3D != 0 && (fmt.channels() != 1 || a.flags & CTRLPAN != 0) { return Err(E_INVALIDARG); }
    if a.flags & CTRLFX != 0 && a.bytes < fmt.rate() * u32::from(fmt.align()) * 150 / 1000 {
        return Err(DSERR_BUFFERTOOSMALL);
    }
    Ok(())
}

/// playback-buffer creation over the complete lattice of named formats, boundary sizes and
/// one/two/three-flag combinations of the public flag tokens
#[test]
fn playback_creation_validation_follows_the_measured_table() {
    let formats = [
        None,
        Some(WaveKind::Pcm8m8), Some(WaveKind::Pcm8s44), Some(WaveKind::Pcm16m22),
        Some(WaveKind::Pcm16s44), Some(WaveKind::Pcm16s48), Some(WaveKind::Float32s44),
        Some(WaveKind::BadTag), Some(WaveKind::BadAlign),
    ];
    let bytes = [0, 1, 3, 4, 1000, 26459, 26460, 0x0fff_ffff, 0x1000_0000];
    let bits = [PRIMARY, STATIC, LOCHW, LOCSW, CTRL3D, CTRLFREQUENCY, CTRLPAN, CTRLVOLUME, CTRLPOSNOTIFY, CTRLFX, STICKY, GLOBAL, POS2, MUTE3D, LOCDEFER];
    let mut flags = vec![0, 0x1f0, 0x8000_0000];
    flags.extend(bits);
    for (i, &x) in bits.iter().enumerate() {
        for &y in &bits[i + 1..] { flags.push(x | y); }
    }
    flags.extend([
        CTRL3D | MUTE3D | STICKY,
        CTRL3D | MUTE3D | POS2,
        LOCHW | LOCSW | LOCDEFER,
        PRIMARY | CTRL3D | MUTE3D,
        PRIMARY | CTRL3D | CTRLPAN,
        PRIMARY | STICKY | POS2 | LOCDEFER,
    ]);
    for format in formats {
        for bytes in bytes {
            for flags in &flags {
                let ask = CreateAsk { bytes, format, flags: *flags };
                assert_eq!(create_verdict(ask), playback_table(ask), "{format:?} {bytes} {flags:x}");
            }
        }
    }
}

fn lock_table(size: u32, offset: u32, bytes: u32, flags: u32, write_cursor: u32) -> Result<(u32, u32, u32), u32> {
    if flags & !3 != 0 { return Err(E_INVALIDARG); }
    if flags & 2 != 0 {
        if offset >= size { return Err(E_INVALIDARG); }
        return Ok((offset, size - offset, offset));
    }
    if bytes == 0 { return Err(E_INVALIDARG); }
    let at = if flags & 1 != 0 { write_cursor % size.max(1) } else { offset };
    if at >= size || bytes > size { return Err(E_INVALIDARG); }
    let n1 = (size - at).min(bytes);
    Ok((at, n1, bytes - n1))
}

/// every lock offset, size and flag of the small wrap lattice
#[test]
fn lock_ranges_follow_the_wrap_arithmetic() {
    for size in [4, 8] {
        for offset in 0..=size + 2 {
            for bytes in 0..=size + 4 {
                for flags in 0..8 {
                    for cursor in 0..=size + 2 {
                        assert_eq!(lock_range(size, offset, bytes, flags, cursor), lock_table(size, offset, bytes, flags, cursor));
                    }
                }
            }
        }
    }
}

fn notify_table(size: u32, align: u32, positions: &[u32]) -> bool {
    let mut seen = Vec::new();
    for &p in positions {
        if p != DSBPN_OFFSETSTOP && p >= size { return false; }
        let q = if p == DSBPN_OFFSETSTOP { p } else { p / align * align };
        if seen.contains(&q) { return false; }
        seen.push(q);
    }
    true
}

/// every notification array through length three of the small rounding lattice
#[test]
fn notification_positions_round_down_without_collisions() {
    let values = [0, 1, 2, 3, 7, 8, DSBPN_OFFSETSTOP];
    for align in [1, 2, 4] {
        for len in 0..=3 {
            let total = values.len().pow(len);
            for mut n in 0..total {
                let mut positions = Vec::new();
                for _ in 0..len {
                    positions.push(values[n % values.len()]);
                    n /= values.len();
                }
                assert_eq!(notify_valid(8, align, &positions), notify_table(8, align, &positions), "{align} {positions:x?}");
            }
        }
    }
}

/// control ranges, play-status transitions and the duplicate's shared-memory/copied-control split
#[test]
fn playback_state_controls_and_duplicate_follow_their_tables() {
    for v in [0, 1, 99, 100, 101, 44100, 200000, 200001] {
        let out = run(&format!("ds8\ndscoop 2\ndsbuf 0 4096 pcm16s44 freq\ndsbset 0 freq {v}\ndsbget 0 freq\n"));
        let valid = v == 0 || (100..=200000).contains(&v);
        let value = if v == 0 { 44100 } else if valid { v } else { 44100 };
        assert_eq!(out[3], format!("bset freq {:08x}", if valid { 0 } else { E_INVALIDARG }));
        assert_eq!(out[4], format!("bget freq 00000000 {value}"));
    }
    for (kind, lo, hi) in [("pan", -10000, 10000), ("vol", -10000, 0)] {
        for v in [lo - 1, lo, -1, 0, 1, hi, hi + 1] {
            let flags = if kind == "pan" { "pan" } else { "vol" };
            let out = run(&format!("ds8\ndscoop 2\ndsbuf 0 4096 pcm16s44 {flags}\ndsbset 0 {kind} {v}\ndsbget 0 {kind}\n"));
            let valid = (lo..=hi).contains(&v);
            assert_eq!(out[3], format!("bset {kind} {:08x}", if valid { 0 } else { E_INVALIDARG }));
            assert_eq!(out[4], format!("bget {kind} 00000000 {}", if valid { v } else { 0 }));
        }
    }
    for v in [0, 1, 3, 4, 4095, 4096, 4097] {
        let out = run(&format!("ds8\ndscoop 2\ndsbuf 0 4096 pcm16s44 freq\ndsbset 0 pos {v}\ndsbget 0 pos\n"));
        let valid = v < 4096;
        let pos = if valid { v / 4 * 4 } else { 0 };
        assert_eq!(out[3], format!("bset pos {:08x}", if valid { 0 } else { E_INVALIDARG }));
        assert_eq!(out[4], format!("bget pos 00000000 {pos} {pos}"));
    }
    for flags in [0, 1, 2, 16, 0xffffffffu32] {
        let out = run(&format!("ds8\ndscoop 2\ndsbuf 0 4096 pcm16s44 freq\ndsbplay 0 {flags}\ndsbget 0 status\ndsbstop 0\ndsbget 0 status\n"));
        let ok = flags & !1 == 0;
        assert_eq!(out[3], format!("bplay {:08x}", if ok { 0 } else { E_INVALIDARG }));
        assert_eq!(out[4], format!("bget status 00000000 {:08x}", if ok { 1 + u32::from(flags == 1) * 4 } else { 0 }));
        assert_eq!(out[6], "bget status 00000000 00000000");
    }

    let out = run(concat!(
        "ds8\ndscoop 2\ndsbuf 0 4096 pcm16s44 freq pan vol\n",
        "dsbset 0 freq 11025\ndsbset 0 pan -100\ndsbset 0 vol -500\n",
        "dsblock 0 0 8 0\ndsbwrite 0 1\ndsbunlock 0\ndsbdup 1 0\n",
        "dsbget 1 freq\ndsbget 1 pan\ndsbget 1 vol\ndsblock 1 0 8 0\ndsbunlock 1\n",
        "dsbset 0 freq 44100\ndsbget 1 freq\n",
    ));
    assert_eq!(out[10], "bget freq 00000000 11025");
    assert_eq!(out[11], "bget pan 00000000 -100");
    assert_eq!(out[12], "bget vol 00000000 -500");
    assert!(out[13].starts_with("block 00000000 8 0 2101c54fd1d01ab2 "), "{}", out[13]);
    assert_eq!(out[16], "bget freq 00000000 11025");
}

fn zero3(w: &[u32]) -> bool { w.iter().all(|&x| x == 0 || x == 0x8000_0000) }
fn frange(w: u32, lo: f32, hi: f32) -> bool {
    let v = f32::from_bits(w);
    !(v < lo || v > hi)
}
fn listener_table(kind: &str, words: &[u32]) -> bool {
    match kind {
        "pos" | "vel" => true,
        "orient" => !zero3(&words[0..3]) && !zero3(&words[3..6]),
        "distance" => {
            let v = f32::from_bits(words[0]);
            v.is_nan() || (v.is_finite() && v > 0.0)
        }
        "doppler" | "rolloff" => frange(words[0], 0.0, 10.0),
        _ => false,
    }
}
fn buffer3d_table(kind: &str, words: &[u32]) -> bool {
    match kind {
        "pos" | "vel" => true,
        "coneorient" => !zero3(&words[0..3]),
        "coneangles" => words[0] <= 360 && words[1] <= 360 && words[0] <= words[1],
        "conevol" => (words[0] as i32) >= -10000 && (words[0] as i32) <= 0,
        "mindist" | "maxdist" => {
            let v = f32::from_bits(words[0]);
            v > 0.0 || v == f32::INFINITY
        }
        "mode" => words[0] <= 2,
        _ => false,
    }
}

/// the boundary lattice of every scalar and orientation validation rule, plus the three apply
/// values through deferred commit
#[test]
fn threed_validation_and_deferred_commit_follow_the_tables() {
    let fbits = [
        0, 0x8000_0000, 0x3f80_0000, 0xbf80_0000, 0x4120_0000, 0x4120_0001,
        0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0xffc0_0000,
    ];
    for kind in ["distance", "doppler", "rolloff"] {
        for w in fbits {
            assert_eq!(listener_valid(kind, &[w]), listener_table(kind, &[w]), "{kind} {w:08x}");
        }
    }
    for x in fbits {
        for y in fbits {
            let words = [x, 0, 0, y, 0, 0];
            assert_eq!(listener_valid("orient", &words), listener_table("orient", &words));
            assert_eq!(buffer3d_valid("coneorient", &words[..3]), buffer3d_table("coneorient", &words[..3]));
        }
    }
    for inside in [0, 1, 359, 360, 361, u32::MAX] {
        for outside in [0, 1, 359, 360, 361, u32::MAX] {
            let words = [inside, outside];
            assert_eq!(buffer3d_valid("coneangles", &words), buffer3d_table("coneangles", &words));
        }
    }
    for w in [0xFFFF_D8F0, 0xFFFF_D8EF, 0, 1, u32::MAX] {
        assert_eq!(buffer3d_valid("conevol", &[w]), buffer3d_table("conevol", &[w]));
    }
    for kind in ["mindist", "maxdist"] {
        for w in fbits {
            assert_eq!(buffer3d_valid(kind, &[w]), buffer3d_table(kind, &[w]));
        }
    }
    for w in [0, 1, 2, 3, u32::MAX] {
        assert_eq!(buffer3d_valid("mode", &[w]), buffer3d_table("mode", &[w]));
    }

    for apply in [0, 1, 2] {
        let out = run(&format!(concat!(
            "ds8\ndscoop 2\ndsbuf 0 0 none primary ctrl3d\ndsbuf 1 4096 pcm16m22 ctrl3d\n",
            "ds3lset 0 pos 0x3f800000 0 0 {}\nds3lget 0 pos\n",
            "ds3bset 1 pos 0x40000000 0 0 {}\nds3bget 1 pos\n",
            "ds3lcommit 0\nds3lget 0 pos\nds3bget 1 pos\n",
        ), apply, apply));
        let ok = apply <= 1;
        assert_eq!(out[4], format!("l3set pos {:08x}", if ok { 0 } else { E_INVALIDARG }));
        assert_eq!(out[6], format!("b3set pos {:08x}", if ok { 0 } else { E_INVALIDARG }));
        let immediate = apply == 0;
        assert_eq!(out[5], format!("l3get pos 00000000 {} 00000000 00000000", if immediate { "3f800000" } else { "00000000" }));
        assert_eq!(out[7], format!("b3get pos 00000000 {} 00000000 00000000", if immediate { "40000000" } else { "00000000" }));
        assert_eq!(out[9], format!("l3get pos 00000000 {} 00000000 00000000", if ok { "3f800000" } else { "00000000" }));
        assert_eq!(out[10], format!("b3get pos 00000000 {} 00000000 00000000", if ok { "40000000" } else { "00000000" }));
    }
}

fn effect_table(kind: FxKind, i: usize, w: u32) -> bool {
    match (kind, i) {
        (FxKind::Gargle, 0) => (1..=1000).contains(&w),
        (FxKind::Gargle, 1) => w <= 1,
        (FxKind::Chorus | FxKind::Flanger, 0 | 1) => frange(w, 0.0, 100.0),
        (FxKind::Chorus | FxKind::Flanger, 2) => frange(w, -99.0, 99.0),
        (FxKind::Chorus | FxKind::Flanger, 3) => frange(w, 0.0, 10.0),
        (FxKind::Chorus | FxKind::Flanger, 4) => w <= 1,
        (FxKind::Chorus, 5) => frange(w, 0.0, 20.0),
        (FxKind::Flanger, 5) => frange(w, 0.0, 4.0),
        (FxKind::Chorus | FxKind::Flanger, 6) => w <= 4,
        (FxKind::Echo, 0 | 1) => frange(w, 0.0, 100.0),
        (FxKind::Echo, 2 | 3) => frange(w, 1.0, 2000.0),
        (FxKind::Echo, 4) => w <= 1,
        (FxKind::Distortion, 0) => frange(w, -60.0, 0.0),
        (FxKind::Distortion, 1) => frange(w, 0.0, 100.0),
        (FxKind::Distortion, _) => frange(w, 100.0, 8000.0),
        (FxKind::Compressor, 0) => frange(w, -60.0, 60.0),
        (FxKind::Compressor, 1) => frange(w, 0.01, 500.0),
        (FxKind::Compressor, 2) => frange(w, 50.0, 3000.0),
        (FxKind::Compressor, 3) => frange(w, -60.0, 0.0),
        (FxKind::Compressor, 4) => frange(w, 1.0, 100.0),
        (FxKind::Compressor, 5) => frange(w, 0.0, 4.0),
        (FxKind::ParamEq, 0) => frange(w, 80.0, 16000.0),
        (FxKind::ParamEq, 1) => frange(w, 1.0, 36.0),
        (FxKind::ParamEq, 2) => frange(w, -15.0, 15.0),
        (FxKind::Waves, 0 | 1) => frange(w, -96.0, 0.0),
        (FxKind::Waves, 2) => frange(w, 0.001, 3000.0),
        (FxKind::Waves, 3) => frange(w, 0.001, 0.999),
        (FxKind::I3dl2, _) => true,
        _ => unreachable!(),
    }
}
fn effect_set_table(kind: FxKind, old: &[u32], new: &[u32]) -> (u32, Vec<u32>) {
    let mut out = old.to_vec();
    if new.len() != kind.words() || old.len() != kind.words() { return (E_INVALIDARG, out); }
    let mut status = 0;
    for i in 0..kind.words() {
        if !effect_table(kind, i, new[i]) { return (E_INVALIDARG, out); }
        let mut stored = new[i];
        if kind == FxKind::ParamEq && i == 0 && f32::from_bits(stored) > 14700.0 {
            stored = 14700.0f32.to_bits();
            status = 1;
        }
        out[i] = stored;
    }
    (status, out)
}

/// every effect field over the scalar boundary lattice, the field-order prefix rule, the fixed
/// chain table and the unregistered I3DL2 class table
#[test]
fn effect_chains_and_parameters_follow_the_measured_tables() {
    let kinds = [
        FxKind::Gargle, FxKind::Chorus, FxKind::Flanger, FxKind::Echo, FxKind::Distortion,
        FxKind::Compressor, FxKind::ParamEq, FxKind::I3dl2, FxKind::Waves,
    ];
    let lattice = [
        0, 1, 2, 4, 10, 20, 100, 1000, u32::MAX,
        0x3a83_126f, 0x3f00_0000, 0x3f80_0000, 0x4000_0000, 0x4080_0000, 0x4120_0000,
        0x42c8_0000, 0x447a_0000, 0x45fa_0000, 0x461c_4000, 0xc1a0_0000, 0xc2c8_0000,
        0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0xffc0_0000,
    ];
    for kind in kinds {
        assert_eq!(kind.defaults().len(), kind.words());
        for field in 0..kind.words() {
            for &w in &lattice {
                let mut new = kind.defaults().to_vec();
                new[field] = w;
                assert_eq!(fx_set_parameters(kind, kind.defaults(), &new), effect_set_table(kind, kind.defaults(), &new), "{kind:?} {field} {w:08x}");
            }
        }
        if kind.words() >= 2 {
            let old = kind.defaults();
            let alt = lattice.iter().copied().find(|&w| w != old[0] && effect_table(kind, 0, w));
            let bad = lattice.iter().copied().find(|&w| !effect_table(kind, 1, w));
            if let (Some(alt), Some(bad)) = (alt, bad) {
                let mut new = old.to_vec();
                new[0] = alt;
                new[1] = bad;
                let (hr, out) = fx_set_parameters(kind, old, &new);
                assert_eq!(hr, E_INVALIDARG);
                assert_eq!(out[0], alt);
                assert_eq!(out[1], old[1]);
            }
        }
    }
    let parameq = [14701.0f32.to_bits(), 0x4140_0000, 0];
    assert_eq!(fx_set_parameters(FxKind::ParamEq, FxKind::ParamEq.defaults(), &parameq).0, 1);
    assert_eq!(fx_set_parameters(FxKind::ParamEq, FxKind::ParamEq.defaults(), &parameq).1[0], 14700.0f32.to_bits());

    let out = run(concat!(
        "ds8\ndscoop 2\ndsbuf 0 32768 pcm16s44 fx\n",
        "dsbfx 0 echo distortion compressor parameq waves\n",
        "dsbacquire 0 0 5\ndsbfxobj 0 0 echo\ndsbfxobj 0 1 echo\ndsbfxobj 0 0 gargle\ndsbfx 0\ndsbfxget 0 echo\n",
    ));
    assert_eq!(out[3..], strings(&[
        "bfx 00000000 2 2 2 2 2", "bacquire 88780032 2 2 2 2 2", "bfxobj 00000000", "bfxobj 88781161",
        "bfxobj 88781161", "bfx 80070057", "bfxget 00000000 42480000 42480000 43fa0000 43fa0000 00000000",
    ]));
    let out = run(concat!(
        "ds8\ndscoop 2\ndsbuf 0 32768 pcm16s44 fx\n",
        "dsbfx 0 i3dl2\ndsbfxobj 0 0 i3dl2\ndsbfxget 0 i3dl2\ndsbfxpreset 0 0\ndsbfxgetpreset 0\ndsbfxquality 0 0\ndsbfxgetquality 0\n",
    ));
    assert_eq!(out[3..], strings(&[
        "bfx 80040154 5", "bfxobj 88781161", "bfxget obj 88781161", "bfxpreset obj 88781161",
        "bfxgetpreset obj 88781161", "bfxquality obj 88781161", "bfxgetquality obj 88781161",
    ]));
}

fn capture_table(bytes: u32, format: Option<WaveKind>, ctrlfx: bool) -> Result<(), u32> {
    let Some(fmt) = format else { return Err(E_INVALIDARG) };
    if !(4..0x1000_0000).contains(&bytes) { return Err(E_INVALIDARG); }
    match fmt {
        WaveKind::BadTag => return Err(DSERR_BADFORMAT),
        WaveKind::BadAlign => return Err(E_INVALIDARG),
        _ => {}
    }
    if bytes % u32::from(fmt.align()) != 0 { return Err(E_INVALIDARG); }
    if ctrlfx && bytes == 0 { return Err(E_INVALIDARG); }
    Ok(())
}

/// capture creation over the format/alignment lattice, start-status transitions, and the fixed
/// effect-object failure table on both capture versions
#[test]
fn capture_buffer_validation_state_and_effects_follow_the_tables() {
    let formats = [
        None,
        Some(WaveKind::Pcm8m8), Some(WaveKind::Pcm8s44), Some(WaveKind::Pcm16m22),
        Some(WaveKind::Pcm16s44), Some(WaveKind::Pcm16s48), Some(WaveKind::Float32s44),
        Some(WaveKind::BadTag), Some(WaveKind::BadAlign),
    ];
    for format in formats {
        for bytes in [0, 1, 2, 3, 4, 5, 8, 4095, 4096, 0x0fff_ffff, 0x1000_0000] {
            for ctrlfx in [false, true] {
                assert_eq!(capture_create_verdict(bytes, format, ctrlfx), capture_table(bytes, format, ctrlfx), "{format:?} {bytes} {ctrlfx}");
            }
        }
    }
    for flags in [0, 1, 2, 0xffffffffu32] {
        let out = run(&format!("dscap8\ncapbuf 0 4096 pcm16s44\ncapbstart 0 {flags}\ncapbget 0 status\ncapbstop 0\ncapbget 0 status\n"));
        let ok = flags & !1 == 0;
        assert_eq!(out[2], format!("capbstart {:08x}", if ok { 0 } else { E_INVALIDARG }));
        assert_eq!(out[3], format!("capbget status 00000000 {:08x}", if ok { 1 + u32::from(flags == 1) * 2 } else { 0 }));
        assert_eq!(out[5], "capbget status 00000000 00000000");
    }
    let out = run(concat!(
        "dscap8\ncapbuf 0 4096 pcm16s44 fx aec ns\n",
        "capbfxstatus 0 2\ncapbfxobj 0 0 aec\ncapbfxobj 0 0 ns\ncapbfxget 0 aec\ncapbfxset 0 ns 00000000\ncapbfxreset 0 aec\ncapbfxaecstatus 0\n",
    ));
    assert_eq!(out[2..], strings(&[
        "capbfxstatus 80070057 cccccccc cccccccc", "capbfxobj 88781161", "capbfxobj 88781161",
        "capbfxget obj 88781161", "capbfxset obj 88781161", "capbfxreset obj 88781161", "capbfxaecstatus obj 88781161",
    ]));
    let out = run("dscap\ncapbuf 0 4096 pcm16s44\ncapbfxstatus 0 2\ncapbfxget 0 aec\ncapbfxreset 0 ns\n");
    assert_eq!(out[2..], strings(&["nocapbuf8", "capbfxget obj 80070057", "capbfxreset obj 80070057"]));
}
