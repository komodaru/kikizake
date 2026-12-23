//! The dsound suite: DirectSound and DirectSoundCapture validation, state, memory locks,
//! notifications, 3D parameters, software effects, capture effects and full duplex. The cases
//! avoid device names, caps bits, positions advanced by time and captured audio, all of which
//! depend on the machine rather than the API contract being measured.

use super::*;

fn case(s: &mut String, name: &str, lines: &[String]) {
    writeln!(s, "case {name}");
    for line in lines {
        writeln!(s, "{line}");
    }
    writeln!(s, "end");
}
fn lines<const N: usize>(v: [&str; N]) -> Vec<String> {
    v.into_iter().map(str::to_string).collect()
}
fn bits(x: f32) -> String { format!("0x{:08x}", x.to_bits()) }
fn words_hex(words: &[u32]) -> String {
    words.iter().flat_map(|w| w.to_le_bytes()).map(|b| format!("{b:02x}")).collect()
}
fn mutate(base: &[u32], index: usize, value: u32) -> Vec<u32> {
    let mut v = base.to_vec();
    v[index] = value;
    v
}
fn mutations(base: &[u32], index: usize, values: &[u32]) -> Vec<Vec<u32>> {
    values.iter().map(|&v| mutate(base, index, v)).collect()
}
fn fxcase(s: &mut String, name: &str, fx: &str, sets: &[Vec<u32>]) {
    let mut v = lines([
        "ds8", "dscoop 2", "dsbuf 0 32768 pcm16s44 fx freq pan vol",
    ]);
    v.push(format!("dsbfx 0 {fx}"));
    v.push(format!("dsbfxget 0 {fx}"));
    for words in sets {
        v.push(format!("dsbfxset 0 {fx} {}", words_hex(words)));
        v.push(format!("dsbfxget 0 {fx}"));
    }
    case(s, name, &v);
}

pub fn dsound() -> String {
    let mut s = String::from("# kikizake suite dsound: DirectSound and DirectSoundCapture conformance (SPEC.md). Made by `kikizake gen dsound`.\n");

    case(&mut s, "create7", &lines(["ds", "dsinit", "dsverify"]));
    let mut create8 = lines(["ds8"]);
    for level in [0, 1, 2, 3, 4, 5, 0xffffffffu32] {
        create8.push(format!("dscoop {level}"));
    }
    create8.extend(lines(["dsinit", "dsverify"]));
    case(&mut s, "create8-coop", &create8);
    case(&mut s, "device-misc", &lines([
        "ds8", "dscoop 2", "dscaps", "dscompact", "dsspeaker",
        "dsspeakerset 0", "dsspeaker", "dsspeakerset 4", "dsspeaker", "dsspeakerset 9", "dsspeaker",
        "dsspeakerset 10", "dsspeaker", "dsspeakerset 0x140004", "dsspeaker", "dsspeakerset 0xffffffff", "dsspeaker",
    ]));
    case(&mut s, "enum-deviceid", &lines([
        "dsenum", "dsenumw", "dscenum", "dscenumw", "dsdeviceid null", "dsdeviceid zero",
        "dsdeviceid playback", "dsdeviceid capture", "dsdeviceid voiceplayback", "dsdeviceid voicecapture",
    ]));

    let mut create = lines([
        "ds8", "dscoop 2", "dsbuf 0 1000 pcm16s44 freq pan vol", "dsbcaps 0", "dsbfmt 0",
    ]);
    for n in [0, 1, 3, 4, 1001, 0x0ffffffe, 0x0fffffff, 0x10000000] {
        create.push(format!("dsbuf 1 {n} pcm16s44 freq"));
    }
    create.extend(lines([
        "dsbuf 1 1000 badtag freq", "dsbuf 1 1000 badalign freq", "dsbuf 1 1000 pcm16s44 x80000000",
        "dsbuf 2 0 none primary", "dsbuf 2 1000 none primary", "dsbuf 2 0 pcm16s44 primary", "dsbuf 3 1000 pcm16s44 primary freq",
    ]));
    case(&mut s, "buffer-create-errors", &create);

    let mut matrix = lines(["ds8", "dscoop 2"]);
    for (i, fmt) in ["pcm8m8", "pcm8s44", "pcm16m22", "pcm16s44", "pcm16s48", "float32s44"].iter().enumerate() {
        matrix.push(format!("dsbuf {i} 4096 {fmt} freq"));
        matrix.push(format!("dsbfmt {i}"));
    }
    matrix.extend(lines([
        "dsbuf 0 4096 pcm16s44 lochw freq", "dsbuf 0 4096 pcm16s44 locsw freq", "dsbuf 0 4096 pcm16s44 lochw locsw freq",
        "dsbuf 0 4096 pcm16s44 static freq", "dsbuf 0 4096 pcm16s44 static lochw freq", "dsbuf 0 4096 pcm16s44 static locsw freq",
        "dsbuf 0 4096 pcm16s44 posnotify", "dsbuf 0 4096 pcm16s44 pos2 freq", "dsbuf 0 4096 pcm16s44 sticky freq",
        "dsbuf 0 4096 pcm16s44 global freq", "dsbuf 0 4096 pcm16s44 defer freq", "dsbuf 0 4096 pcm16s44 ctrlall",
        "dsbuf 0 4096 pcm16s44 mute3d", "dsbuf 0 4096 pcm16s44 mute3d ctrl3d", "dsbuf 0 4096 pcm16m22 mute3d ctrl3d",
        "dsbuf 0 4096 pcm16s44 locsw defer", "dsbuf 0 4096 pcm16s44 lochw defer", "dsbuf 0 4096 pcm16s44 static locsw freq",
        "dsbuf 0 4096 pcm16s44 sticky global freq", "dsbuf 0 4096 pcm16s44 pos2 defer freq", "dsbuf 0 4096 pcm16s44 posnotify fx",
    ]));
    case(&mut s, "buffer-create-matrix", &matrix);
    case(&mut s, "buffer-create-primary-flags", &lines([
        "ds8", "dscoop 2",
        "dsbuf 0 0 none primary static", "dsbuf 0 0 none primary locsw", "dsbuf 0 0 none primary lochw",
        "dsbuf 0 0 none primary lochw locsw", "dsbuf 0 0 none primary locsw defer", "dsbuf 0 0 none primary lochw defer",
        "dsbuf 0 0 none primary defer", "dsbuf 0 0 none primary mute3d", "dsbuf 0 0 none primary mute3d ctrl3d",
        "dsbuf 0 0 none primary ctrl3d pan", "dsbuf 0 0 none primary ctrl3d vol", "dsbuf 0 0 none primary ctrl3d freq",
        "dsbuf 0 0 none primary sticky", "dsbuf 0 0 none primary global", "dsbuf 0 0 none primary pos2",
        "dsbuf 0 0 none primary pan", "dsbuf 0 0 none primary vol", "dsbuf 0 0 none primary freq",
        "dsbuf 0 0 none primary posnotify", "dsbuf 0 0 none primary fx", "dsbuf 0 0 none primary x80000000",
    ]));
    case(&mut s, "fx-create", &lines([
        "ds8", "dscoop 2",
        "dsbuf 0 4096 pcm16m22 ctrl3d", "dsbuf 0 4096 pcm16s44 ctrl3d", "dsbuf 0 4096 pcm16m22 ctrl3d pan",
        "dsbuf 0 4096 pcm16m22 ctrl3d freq", "dsbuf 0 8192 pcm16s44 fx", "dsbuf 0 16384 pcm16s44 fx",
        "dsbuf 0 26459 pcm16s44 fx", "dsbuf 0 26460 pcm16s44 fx", "dsbuf 0 32768 pcm16s44 fx locsw",
        "dsbuf 0 32768 pcm16s44 fx ctrlall",
    ]));

    let mut state = lines([
        "ds8", "dscoop 2", "dsbuf 0 4096 pcm16s44 freq pan vol", "dsbget 0 freq", "dsbget 0 pan",
        "dsbget 0 vol", "dsbget 0 status", "dsbget 0 pos",
    ]);
    for v in [0, 1, 99, 100, 101, 44100, 100000, 100001, 200000, 200001] {
        state.push(format!("dsbset 0 freq {v}"));
        state.push("dsbget 0 freq".into());
    }
    for v in [-10001, -10000, -1, 0, 1, 10000, 10001] {
        state.push(format!("dsbset 0 pan {v}"));
        state.push("dsbget 0 pan".into());
    }
    for v in [-10001, -10000, -1, 0, 1, 10000, 10001] {
        state.push(format!("dsbset 0 vol {v}"));
        state.push("dsbget 0 vol".into());
    }
    for v in [0, 1, 3, 4, 5, 4095, 4096, 4097, 8192] {
        state.push(format!("dsbset 0 pos {v}"));
        state.push("dsbget 0 pos".into());
    }
    case(&mut s, "buffer-state", &state);

    let mut play = lines(["ds8", "dscoop 2", "dsbuf 0 4096 pcm16s44 freq", "dsbget 0 status"]);
    for flags in [0, 1, 2, 16, 0xffffffffu32] {
        play.push(format!("dsbplay 0 {flags}"));
        play.extend(lines(["dsbget 0 status", "dsbstop 0", "dsbget 0 status"]));
    }
    play.extend(lines(["dsbrestore 0", "dsbinit 0"]));
    case(&mut s, "buffer-play", &play);

    let mut primary = lines([
        "ds8", "dscoop 2", "dsbuf 0 0 none primary", "dsbcaps 0", "dsbfmt 0",
        "dsbget 0 freq", "dsbget 0 pan", "dsbget 0 vol", "dsbget 0 status", "dsbget 0 pos",
    ]);
    for fmt in ["pcm16s44", "pcm8m8", "float32s44", "badtag", "badalign", "none"] {
        primary.push(format!("dsbsetfmt 0 {fmt}"));
        primary.push("dsbfmt 0".into());
    }
    primary.extend(lines([
        "dsbcaps 0", "dsbset 0 freq 44100", "dsbset 0 pan 0", "dsbset 0 vol 0", "dsbset 0 pos 0",
        "dsbplay 0 0", "dsbget 0 status", "dsbstop 0", "dsblock 0 0 16 0", "dsbwrite 0 1", "dsbunlock 0",
        "dsbnotify 0 0", "dsbuf 1 4096 pcm16s44 freq", "dsbsetfmt 1 pcm8m8", "dsbfmt 1", "dsbinit 0", "dsbrestore 0",
    ]));
    case(&mut s, "buffer-primary", &primary);
    case(&mut s, "buffer-primary-writeprimary", &lines([
        "ds8", "dscoop 4", "dsbuf 0 0 none primary", "dsbget 0 pos", "dsbset 0 pos 0",
        "dsbsetfmt 0 pcm16s44", "dsbfmt 0", "dsblock 0 0 8 0", "dsbwrite 0 1", "dsbunlock 0",
        "dsblock 0 0 16 0", "dsbunlock 0",
    ]));

    let mut lock = lines(["ds8", "dscoop 2", "dsbuf 0 4096 pcm16s44 freq"]);
    for (off, bytes, flags) in [
        (0, 0, 0), (0, 1, 0), (0, 4, 0), (1, 4, 0), (4095, 1, 0), (4095, 2, 0),
        (4096, 0, 0), (4096, 1, 0), (4097, 1, 0), (0, 4096, 0), (0, 4097, 0), (4080, 32, 0),
        (0, 0, 1), (0, 1, 1), (100, 0, 1), (4096, 1, 1), (0, 4097, 1),
        (0, 0, 2), (1, 0, 2), (0, 16, 2), (0, 16, 3), (0, 16, 4),
    ] {
        lock.push(format!("dsblock 0 {off} {bytes} {flags}"));
        lock.push("dsbunlock 0".into());
    }
    case(&mut s, "lock-grid", &lock);

    case(&mut s, "lock-memory", &lines([
        "ds8", "dscoop 2", "dsbuf 0 4096 pcm16s44 freq",
        "dsblock 0 0 32 0", "dsbwrite 0 1234", "dsbunlock 0", "dsblock 0 0 32 0", "dsbunlock 0",
        "dsblock 0 4080 32 0", "dsbwrite 0 99", "dsbunlock 0", "dsblock 0 4080 32 0", "dsbunlock 0",
        "dsbwrite 0 99", "dsbunlock 0",
    ]));
    case(&mut s, "buffer-duplicate", &lines([
        "ds8", "dscoop 2", "dsbuf 0 4096 pcm16s44 freq pan vol posnotify",
        "dsbset 0 vol -100", "dsblock 0 0 16 0", "dsbwrite 0 7", "dsbunlock 0", "dsbdup 1 0",
        "dsblock 1 0 16 0", "dsbunlock 1", "dsbget 1 vol", "dsbset 1 vol -200", "dsbget 0 vol", "dsbget 1 vol",
        "dsbinit 0", "dsbrestore 0",
    ]));

    let mut notify = lines(["ds8", "dscoop 2", "dsbuf 0 4096 pcm16s44 posnotify"]);
    for positions in [
        vec![], vec![0], vec![4095], vec![4096], vec![0, 4095], vec![0, 1], vec![1, 2], vec![1, 3], vec![1, 4],
        vec![0xffffffffu32], vec![4095, 0xffffffffu32], vec![0xffffffffu32, 0xffffffffu32], vec![0, 4095, 0xffffffffu32],
    ] {
        let mut line = format!("dsbnotify 0 {}", positions.len());
        for p in positions {
            write!(line, " {p}");
        }
        notify.push(line);
    }
    case(&mut s, "buffer-notify", &notify);
    case(&mut s, "notify-align", &lines([
        "ds8", "dscoop 2", "dsbuf 0 4096 pcm8m8 posnotify", "dsbnotify 0 2 0 1", "dsbnotify 0 2 0 2",
        "dsbuf 1 4096 pcm16s44 freq", "dsbnotify 1 0", "dsbnotify 1 1 0",
    ]));

    let (z, nz, one, two, half, ten, inf, nan, neg1) = (
        bits(0.0), "0x80000000".to_string(), bits(1.0), bits(2.0), bits(0.5), bits(10.0), bits(f32::INFINITY), bits(f32::NAN), bits(-1.0),
    );
    let mut listener = lines([
        "ds8", "dscoop 2", "dsbuf 0 0 none primary ctrl3d", "ds3l 0", "ds3lget 0 all", "ds3lget 0 pos",
        "ds3lget 0 vel", "ds3lget 0 orient", "ds3lget 0 distance", "ds3lget 0 doppler", "ds3lget 0 rolloff", "ds3lcommit 0", "ds3b 0",
    ]);
    let lset = |kind: &str, vals: &[&str], apply: u32| format!("ds3lset 0 {kind} {} {apply}", vals.join(" "));
    listener.extend([
        lset("pos", &[one.as_str(), z.as_str(), nz.as_str()], 0), "ds3lget 0 pos".into(),
        lset("vel", &[nan.as_str(), inf.as_str(), neg1.as_str()], 0), "ds3lget 0 vel".into(),
        lset("orient", &[z.as_str(), z.as_str(), one.as_str(), z.as_str(), one.as_str(), z.as_str()], 0), "ds3lget 0 orient".into(),
        lset("orient", &[z.as_str(), z.as_str(), z.as_str(), z.as_str(), one.as_str(), z.as_str()], 0),
        lset("orient", &[z.as_str(), z.as_str(), one.as_str(), z.as_str(), z.as_str(), nz.as_str()], 0),
        lset("distance", &[z.as_str()], 0), lset("distance", &[half.as_str()], 0), lset("distance", &[inf.as_str()], 0), lset("distance", &[nan.as_str()], 0),
        lset("doppler", &[neg1.as_str()], 0), lset("doppler", &[z.as_str()], 0), lset("doppler", &[ten.as_str()], 0),
        lset("doppler", &["0x41200001"], 0), lset("doppler", &[nan.as_str()], 0),
        lset("rolloff", &[neg1.as_str()], 0), lset("rolloff", &[z.as_str()], 0), lset("rolloff", &[ten.as_str()], 0),
        lset("rolloff", &["0x41200001"], 0), lset("rolloff", &[nan.as_str()], 0),
        lset("pos", &[one.as_str(), z.as_str(), z.as_str()], 2), lset("pos", &[one.as_str(), z.as_str(), z.as_str()], 0xffffffffu32),
        "ds3lget 0 all".into(),
    ]);
    case(&mut s, "threed-listener", &listener);

    let valid3: Vec<String> = [
        one.clone(), z.clone(), z.clone(), z.clone(), z.clone(), z.clone(), z.clone(), z.clone(), one.clone(), z.clone(), one.clone(), z.clone(), one.clone(), one.clone(), one.clone(),
    ].into();
    let mut badfac = valid3.clone();
    badfac[12] = z.clone();
    let mut badorient = valid3.clone();
    for i in 6..9 { badorient[i] = z.clone(); }
    let mut deferred3 = valid3.clone();
    deferred3[0] = two.clone();
    let mut all = lines(["ds8", "dscoop 2", "dsbuf 0 0 none primary ctrl3d"]);
    for (vals, apply) in [(&valid3, 0), (&badfac, 0), (&badorient, 0), (&deferred3, 1), (&valid3, 2)] {
        all.push(format!("ds3lall 0 {} {apply}", vals.join(" ")));
        all.push("ds3lget 0 all".into());
    }
    all.extend(lines(["ds3lcommit 0", "ds3lget 0 all"]));
    case(&mut s, "threed-all", &all);

    case(&mut s, "threed-buffer-all", &lines([
        "ds8", "dscoop 2", "dsbuf 0 0 none primary ctrl3d", "dsbuf 1 4096 pcm16m22 ctrl3d",
        "ds3ball 1 0x3f800000 0x00000000 0x00000000 0x00000000 0x00000000 0x00000000 10 20 0x3f800000 0x00000000 0x00000000 0 0x3f800000 0x42c80000 1 0",
        "ds3bget 1 all",
        "ds3ball 1 0x3f800000 0x00000000 0x00000000 0x00000000 0x00000000 0x00000000 361 20 0x3f800000 0x00000000 0x00000000 0 0x3f800000 0x42c80000 1 0",
        "ds3bget 1 all",
        "ds3ball 1 0x40000000 0x00000000 0x00000000 0x00000000 0x00000000 0x00000000 10 20 0x3f800000 0x00000000 0x00000000 0 0x3f800000 0x42c80000 1 1",
        "ds3bget 1 pos", "ds3lcommit 0", "ds3bget 1 pos",
        "ds3ball 1 0x3f800000 0x00000000 0x00000000 0x00000000 0x00000000 0x00000000 10 20 0x3f800000 0x00000000 0x00000000 0 0x3f800000 0x42c80000 1 2",
    ]));

    let mut b3 = lines([
        "ds8", "dscoop 2", "dsbuf 0 4096 pcm16m22 ctrl3d freq", "ds3b 0", "ds3bget 0 all", "ds3bget 0 pos",
        "ds3bget 0 vel", "ds3bget 0 coneorient", "ds3bget 0 coneangles", "ds3bget 0 conevol", "ds3bget 0 maxdist", "ds3bget 0 mindist", "ds3bget 0 mode",
    ]);
    let bset = |kind: &str, vals: &[String], apply: u32| format!("ds3bset 0 {kind} {} {apply}", vals.join(" "));
    let sv = |v: f32| bits(v);
    b3.extend([
        bset("pos", &[one.clone(), z.clone(), nz.clone()], 0), "ds3bget 0 pos".into(),
        bset("vel", &[nan.clone(), inf.clone(), neg1.clone()], 0), "ds3bget 0 vel".into(),
        bset("coneorient", &[one.clone(), z.clone(), z.clone()], 0), "ds3bget 0 coneorient".into(),
        bset("coneorient", &[z.clone(), z.clone(), nz.clone()], 0),
        bset("coneangles", &["10".into(), "20".into()], 0), "ds3bget 0 coneangles".into(),
        bset("coneangles", &["0".into(), "360".into()], 0),
        bset("coneangles", &["361".into(), "360".into()], 0),
        bset("coneangles", &["30".into(), "20".into()], 0),
        bset("conevol", &["-10000".into()], 0), bset("conevol", &["0".into()], 0),
        bset("conevol", &["1".into()], 0), bset("conevol", &["-10001".into()], 0),
        bset("mindist", &[one.clone()], 0), bset("mindist", &[z.clone()], 0), bset("mindist", &[inf.clone()], 0),
        bset("maxdist", &[sv(100.0)], 0), bset("maxdist", &[neg1.clone()], 0), bset("maxdist", &[inf.clone()], 0),
    ]);
    for mode in [0, 1, 2, 3, 0xffffffffu32] {
        b3.push(bset("mode", &[mode.to_string()], 0));
        b3.push("ds3bget 0 mode".into());
    }
    b3.extend([
        bset("pos", &[one.clone(), z.clone(), z.clone()], 2),
        bset("pos", &[one.clone(), z.clone(), z.clone()], 0xffffffffu32),
        "ds3bget 0 all".into(),
    ]);
    case(&mut s, "threed-buffer", &b3);

    case(&mut s, "threed-listener-deferred", &lines([
        "ds8", "dscoop 2", "dsbuf 0 0 none primary ctrl3d", "dsbuf 1 4096 pcm16m22 ctrl3d",
        "ds3lset 0 pos 0x3f800000 0x00000000 0x00000000 1", "ds3lget 0 pos",
        "ds3bset 1 pos 0x40000000 0x00000000 0x00000000 1", "ds3bget 1 pos",
        "ds3lcommit 0", "ds3lget 0 pos", "ds3bget 1 pos",
        "ds3lset 0 pos 0x40000000 0x00000000 0x00000000 0", "ds3lget 0 pos",
        "ds3lset 0 pos 0x3f800000 0x00000000 0x00000000 2", "ds3lget 0 pos",
        "ds3bset 1 pos 0x3f800000 0x00000000 0x00000000 2", "ds3bget 1 pos",
    ]));

    let mut bdefer = lines(["ds8", "dscoop 2", "dsbuf 0 0 none primary ctrl3d", "dsbuf 1 4096 pcm16m22 ctrl3d"]);
    for apply in [0, 1, 2, 0xffffffffu32] {
        bdefer.push(format!("ds3bset 1 pos {} {z} {z} {apply}", bits(apply as f32)));
        bdefer.extend(lines(["ds3bget 1 pos", "ds3lcommit 0", "ds3bget 1 pos"]));
    }
    case(&mut s, "threed-buffer-deferred", &bdefer);

    let mut chain = lines([
        "ds8", "dscoop 2", "dsbuf 0 32768 pcm16s44 fx freq pan vol", "dsbacquire 0 0 1",
        "dsbfx 0 echo distortion compressor parameq waves", "dsbacquire 0 0 5", "dsbacquire 0 1 1", "dsbacquire 0 0 0",
    ]);
    for fx in ["echo", "distortion", "compressor", "parameq", "waves", "gargle"] {
        chain.push(format!("dsbfxobj 0 0 {fx}"));
        chain.push(format!("dsbfxobj 0 1 {fx}"));
    }
    chain.extend(lines([
        "dsbfxget 0 echo", "dsbfxget 0 distortion", "dsbfxget 0 compressor", "dsbfxget 0 parameq", "dsbfxget 0 waves",
        "dsbfx 0", "dsbfxget 0 echo",
    ]));
    case(&mut s, "fx-chain", &chain);
    case(&mut s, "fx-i3dl2-missing", &lines([
        "ds8", "dscoop 2", "dsbuf 0 32768 pcm16s44 fx", "dsbfx 0 i3dl2", "dsbfxobj 0 0 i3dl2", "dsbfxget 0 i3dl2",
        "dsbfxset 0 i3dl2 000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "dsbfx 0 echo i3dl2 waves", "dsbfxobj 0 0 echo", "dsbfxpreset 0 0", "dsbfxgetpreset 0", "dsbfxquality 0 0", "dsbfxgetquality 0",
    ]));

    fxcase(&mut s, "fx-gargle", "gargle", &[
        vec![20, 0], vec![1, 0], vec![1000, 1], vec![0, 0], vec![1001, 0], vec![20, 2], vec![20, 0xffffffffu32],
    ]);

    let chorus = [0x42480000, 0x41200000, 0x41c80000, 0x3f8ccccd, 1, 0x41800000, 3];
    let mut sets = Vec::new();
    sets.extend(mutations(&chorus, 0, &[0, 0x42c80000, 0x42c80001, 0x7fc00000]));
    sets.extend(mutations(&chorus, 1, &[0, 0x42c80000, 0x42c80001]));
    sets.extend(mutations(&chorus, 2, &[0xc2c60000, 0x42c60000, 0x42c60001, 0xc2c60001]));
    sets.extend(mutations(&chorus, 3, &[0, 0x41200000, 0x41200001]));
    sets.extend(mutations(&chorus, 4, &[0, 1, 2, 0xffffffffu32]));
    sets.extend(mutations(&chorus, 5, &[0, 0x41a00000, 0x41a00001]));
    sets.extend(mutations(&chorus, 6, &[0, 4, 5]));
    fxcase(&mut s, "fx-chorus", "chorus", &sets);

    let flanger = [0x42480000, 0x42c80000, 0xc2480000, 0x3e800000, 1, 0x40000000, 2];
    let mut sets = Vec::new();
    sets.extend(mutations(&flanger, 0, &[0, 0x42c80000, 0x42c80001]));
    sets.extend(mutations(&flanger, 2, &[0xc2c60000, 0x42c60000, 0x42c60001]));
    sets.extend(mutations(&flanger, 4, &[0, 1, 2]));
    sets.extend(mutations(&flanger, 5, &[0, 0x40800000, 0x40800001]));
    sets.extend(mutations(&flanger, 6, &[0, 4, 5]));
    fxcase(&mut s, "fx-flanger", "flanger", &sets);

    let echo = [0x42480000, 0x42480000, 0x43fa0000, 0x43fa0000, 0];
    let mut sets = Vec::new();
    sets.extend(mutations(&echo, 0, &[0, 0x42c80000, 0x42c80001]));
    sets.extend(mutations(&echo, 1, &[0, 0x42c80000, 0x42c80001]));
    sets.extend(mutations(&echo, 2, &[0x3f800000, 0x44fa0000, 0x3f7fffff, 0x44fa0001]));
    sets.extend(mutations(&echo, 3, &[0x3f800000, 0x44fa0000, 0x3f7fffff]));
    sets.extend(mutations(&echo, 4, &[0, 1, 2]));
    fxcase(&mut s, "fx-echo", "echo", &sets);

    let distortion = [0xc1900000, 0x41700000, 0x45160000, 0x45160000, 0x45fa0000];
    let mut sets = Vec::new();
    sets.extend(mutations(&distortion, 0, &[0xc1700000, 0, 0xc1700001, 1]));
    sets.extend(mutations(&distortion, 1, &[0, 0x42c80000, 0x42c80001]));
    sets.extend(mutations(&distortion, 2, &[0x42c80000, 0x45fa0000, 0x42c7ffff, 0x45fa0001]));
    sets.extend(mutations(&distortion, 4, &[0x42c80000, 0x45fa0000, 0x45fa0001]));
    fxcase(&mut s, "fx-distortion", "distortion", &sets);

    let compressor = [0, 0x41200000, 0x43480000, 0xc1a00000, 0x40400000, 0x40800000];
    let mut sets = Vec::new();
    sets.extend(mutations(&compressor, 0, &[0xc1700000, 0x42700000, 0xc1700001, 0x42700001]));
    sets.extend(mutations(&compressor, 1, &[0x3c23d70a, 0x43fa0000, 0x3c23d000, 0x43fa0001]));
    sets.extend(mutations(&compressor, 2, &[0x42480000, 0x453b8000, 0x4247ffff, 0x453b8001]));
    sets.extend(mutations(&compressor, 3, &[0xc1700000, 0, 1]));
    sets.extend(mutations(&compressor, 4, &[0x3f800000, 0x42c80000, 0x3f7fffff, 0x42c80001]));
    sets.extend(mutations(&compressor, 5, &[0, 0x40800000, 0x40800001]));
    fxcase(&mut s, "fx-compressor", "compressor", &sets);

    let parameq = [0x45fa0000, 0x41400000, 0];
    let mut sets = Vec::new();
    sets.extend(mutations(&parameq, 0, &[0x42a00000, 0x45fa0000, 0x467a0000, 0x429fffff, 0x467a0001, 0x7fc00000]));
    sets.extend(mutations(&parameq, 1, &[0x3f800000, 0x42100000, 0x3f7fffff, 0x42100001]));
    sets.extend(mutations(&parameq, 2, &[0xc1700000, 0x41700000, 0xc1700001, 0x41700001]));
    fxcase(&mut s, "fx-parameq", "parameq", &sets);

    let waves = [0, 0, 0x447a0000, 0x3a83126f];
    let mut sets = Vec::new();
    sets.extend(mutations(&waves, 0, &[0xc2c00000, 0, 0xc2c00001, 1]));
    sets.extend(mutations(&waves, 1, &[0xc2c00000, 0, 0xc2c00001]));
    sets.extend(mutations(&waves, 2, &[0x3a83126f, 0x453b8000, 0x3a831000, 0x453b8001]));
    sets.extend(mutations(&waves, 3, &[0x3a83126f, 0x3f7fbe77, 0x3a831000, 0x3f800000]));
    fxcase(&mut s, "fx-waves", "waves", &sets);

    let mut capcreate = lines(["dscap8", "dscapinit", "dscapcaps"]);
    for n in [0, 1, 3, 4, 5, 8, 1000, 1001, 1004, 26460, 0x0ffffffc, 0x0ffffffd, 0x0ffffffe, 0x0fffffff, 0x10000000] {
        capcreate.push(format!("capbuf 0 {n} pcm16s44"));
    }
    capcreate.extend(lines([
        "capbuf 1 1000 badtag", "capbuf 1 1000 badalign", "capbuf 1 1000 none",
        "capbuf 1 1000 pcm8m8", "capbuf 1 1001 pcm8m8", "capbuf 1 1000 pcm16m22", "capbuf 1 1002 pcm16m22",
        "capbuf 1 4096 pcm16s44", "capbcaps 1", "capbfmt 1",
    ]));
    case(&mut s, "capture-create", &capcreate);

    let mut capstate = lines([
        "dscap8", "dscapcaps", "capbuf 0 4096 pcm16s44", "capbcaps 0", "capbfmt 0", "capbget 0 status", "capbget 0 pos", "capbinit 0",
    ]);
    for (off, bytes, flags) in [
        (0, 0, 0), (0, 1, 0), (0, 16, 0), (4095, 2, 0), (4096, 1, 0), (0, 4096, 0), (0, 4097, 0),
        (0, 0, 1), (1, 0, 1), (100, 32, 1), (4095, 16, 1), (4096, 16, 1), (0, 1, 2),
    ] {
        capstate.push(format!("capblock 0 {off} {bytes} {flags}"));
        capstate.push("capbunlock 0".into());
    }
    for flags in [0, 1, 2, 16, 0xffffffffu32] {
        capstate.push(format!("capbstart 0 {flags}"));
        capstate.extend(lines(["capbget 0 status", "capbstop 0", "capbget 0 status"]));
    }
    case(&mut s, "capture-state", &capstate);

    case(&mut s, "capture7", &lines([
        "dscap", "dscapinit", "dscapcaps", "capbuf 0 4096 pcm16s44", "capbfxstatus 0 2", "capbfxobj 0 0 aec", "capbfxget 0 aec",
        "capbfxset 0 aec 000000000000000000000000", "capbfxreset 0 aec", "capbfxaecstatus 0",
    ]));
    case(&mut s, "capture-fx", &lines([
        "dscap8", "capbuf 0 4096 pcm16s44 fx aec ns", "capbcaps 0", "capbfxstatus 0 2",
        "capbfxobj 0 0 aec", "capbfxobj 0 1 aec", "capbfxobj 0 0 ns", "capbfxget 0 aec", "capbfxget 0 ns",
        "capbfxset 0 aec 000000000000000000000000", "capbfxset 0 ns 00000000", "capbfxreset 0 aec", "capbfxreset 0 ns", "capbfxaecstatus 0",
    ]));
    case(&mut s, "fullduplex", &lines(["dsfd"]));
    s
}
