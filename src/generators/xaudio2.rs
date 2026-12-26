//! The xaudio2 suite: XAudio2 validation, voice state, deterministic callback summaries, effect
//! chains and the stock XAPO objects. The cases measure synchronous contracts and use deliberately
//! oversized silences only as a processing-pass boundary; they never print time, device names or
//! processing-pass counts.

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
fn hexle_floats(vals: &[f32]) -> String {
    vals.iter().flat_map(|v| v.to_le_bytes()).map(|b| format!("{b:02x}")).collect()
}

pub fn xaudio2() -> String {
    let mut s = String::from("# kikizake suite xaudio2: XAudio2 conformance (SPEC.md). Made by `kikizake gen xaudio2`.\n");

    case(&mut s, "engine-create", &lines([
        "xa 0 0xffffffff 0", "xaqi", "xaquantum", "xaprocessor",
        "xa 1 0xffffffff 0", "xa 2 0xffffffff 0", "xa 0x10000 0xffffffff 0", "xa 0xffffffff 0xffffffff 0",
        "xa 0 0 0", "xa 0 1 0", "xa 0 2 0", "xa 0 3 0", "xaprocessor",
        "xa 0 0x80000000 0", "xaprocessor", "xa 0 0xffffffff 27", "xa 0 0xffffffff 0xffffffff",
    ]));

    case(&mut s, "engine-ops", &lines([
        "xa 0 0xffffffff 0", "xaperf", "xacommit 0", "xacommit 1", "xacommit 255", "xacommit 256", "xacommit 0xffffffff",
        "xadebug 0 0", "xadebug 0xffffffff 0xffffffff", "xareg", "xareg", "xamaster 2 48000 0 0",
        "xastart", "xasleep 60", "xacb", "xaunreg", "xaunreg", "xastop", "xastart",
    ]));

    let mut master = lines(["xa 0 0xffffffff 0"]);
    for ch in [0, 1, 2, 4, 6, 8, 9, 64, 65] {
        master.push(format!("xamaster {ch} 48000 0 0"));
        master.push("xadestroy m".into());
    }
    for rate in [999, 1000, 192000, 192001, 200000, 200001] {
        master.push(format!("xamaster 2 {rate} 0 0"));
        master.push("xadestroy m".into());
    }
    for flags in [1u32, 2, 0x10000, 0x10001, 0xffffffff] {
        master.push(format!("xamaster 2 48000 {flags} 0"));
        master.push("xadestroy m".into());
    }
    case(&mut s, "master-validation", &master);

    let mut cats = lines(["xa 0 0xffffffff 0"]);
    for cat in [0u32, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 255, 0xffffffff] {
        cats.push(format!("xamaster 2 48000 0 {cat}"));
        cats.push("xadestroy m".into());
    }
    case(&mut s, "master-categories", &cats);

    case(&mut s, "master-masks", &lines([
        "xa 0 0xffffffff 0",
        "xamaster 1 48000 0 0", "xamask", "xavdetails m", "xadestroy m",
        "xamaster 2 48000 0 0", "xamask", "xavdetails m", "xadestroy m",
        "xamaster 4 48000 0 0", "xamask", "xadestroy m",
        "xamaster 6 48000 0 0", "xamask", "xadestroy m",
        "xamaster 8 48000 0 0", "xamask",
    ]));

    case(&mut s, "submix-validation", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0",
        "xasub 0 0 48000 0 0 m null", "xasub 0 1 48000 0 0 m null", "xasub 0 2 48000 0 0 m null",
        "xasub 0 64 48000 0 0 m null", "xasub 0 65 48000 0 0 m null",
        "xasub 0 2 999 0 0 m null", "xasub 0 2 1000 0 0 m null", "xasub 0 2 192000 0 0 m null", "xasub 0 2 192001 0 0 m null",
        "xasub 0 2 200000 0 0 m null", "xasub 0 2 200001 0 0 m null",
        "xasub 0 2 48000 1 0 m null", "xasub 0 2 48000 2 0 m null", "xasub 0 2 48000 8 0 m null", "xasub 0 2 48000 16 0 m null",
        "xasub 0 2 48000 0 0 m null", "xasub 0 2 48000 0 1 m null", "xasub 0 2 48000 0 254 m null",
        "xasub 0 2 48000 0 255 m null", "xasub 0 2 48000 0 256 m null", "xasub 0 2 48000 0 0xffffffff m null", "xavdetails 0",
    ]));

    case(&mut s, "source-create", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0",
        "xasrc 0 pcm16s48 0 0x3f800000 nocb null null", "xavdetails 0",
        "xasrc 0 pcm8m8 0 0x3f800000 nocb null null", "xavdetails 0",
        "xasrc 0 pcm16m22 0 0x3f800000 nocb null null", "xavdetails 0",
        "xasrc 0 float32s44 0 0x3f800000 nocb null null", "xavdetails 0",
        "xasrc 0 extpcm16s44 0 0x3f800000 nocb null null",
        "xasrc 0 extfloat32s44 0 0x3f800000 nocb null null",
        "xasrc 0 badtag 0 0x3f800000 nocb null null", "xasrc 0 badch0 0 0x3f800000 nocb null null",
        "xasrc 0 badch65 0 0x3f800000 nocb null null", "xasrc 0 badrate999 0 0x3f800000 nocb null null",
        "xasrc 0 badalign3 0 0x3f800000 nocb null null", "xasrc 0 badavg 0 0x3f800000 nocb null null",
        "xasrc 0 badbits20 0 0x3f800000 nocb null null", "xasrc 0 badsub 0 0x3f800000 nocb null null",
        "xasrc 0 badcb 0 0x3f800000 nocb null null",
    ]));

    let mut srcflags = lines(["xa 0 0xffffffff 0", "xamaster 2 48000 0 0"]);
    for fl in [1u32, 2, 4, 8, 15, 16, 0xffffffff] {
        srcflags.push(format!("xasrc 0 pcm16s48 {fl} 0x3f800000 nocb null null"));
    }
    for ratio in [0x3a7fffffu32, 0x3a800000, 0x44800000, 0x44800001, 0, 0xbf800000, 0x7f800000, 0x7fc00000] {
        srcflags.push(format!("xasrc 0 pcm16s48 0 0x{ratio:08x} nocb null null"));
    }
    case(&mut s, "source-flags-ratio", &srcflags);

    case(&mut s, "topology", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0",
        "xasub 1 2 48000 0 2 m null", "xasub 2 2 48000 0 1 v1 null", "xasub 3 2 48000 0 0 v2 null",
        "xasub 4 2 48000 0 1 m null", "xasub 5 2 48000 0 1 m null",
        "xasrc 6 pcm16s48 0 0x3f800000 nocb v3 null", "xasrc 7 pcm16s48 8 0x3f800000 nocb v4 null",
        "xavoutvoices 6 v4+v5", "xavoutvoices 6 v1+v2", "xavoutvoices 6 m+v2", "xavoutvoices 6 v2+v2",
        "xavoutvoices 6 zero", "xavoutvoices 6 empty", "xavoutvoices 6 null", "xavoutvoices 6 v6", "xavoutvoices 6 v7",
        "xavoutvoices 7 v4F", "xavoutvoices 7 v4X", "xavoutvoices 6 v4F",
        "xavoutvoices 1 v2", "xavoutvoices 2 v1", "xavoutvoices 4 v5", "xavoutvoices 4 m",
    ]));

    case(&mut s, "topology-rates", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0",
        "xasub 1 2 44100 0 1 m null", "xasub 2 2 48000 0 1 m null", "xasrc 6 pcm16s48 0 0x3f800000 nocb null null",
        "xavoutvoices 6 v1", "xavoutvoices 6 v2", "xavoutvoices 6 v1+v2",
        "xasub 3 2 44100 0 1 v1+v2 null", "xasub 4 2 48000 0 1 v1+v2 null",
    ]));

    let mut vol = lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null", "xavolget 0",
    ]);
    for word in [0x4b800000u32, 0x4b7fffff, 0xcb800000, 0xcb7fffff, 0x4b800001, 0xcb800001, 0x7f800000, 0xff800000, 0x7fc00000] {
        vol.push(format!("xavol 0 0x{word:08x} 0"));
        vol.push("xavolget 0".into());
    }
    vol.extend(lines([
        "xachvolget 0 2", "xachvol 0 1 0 0x3f000000", "xachvol 0 3 0 0x3f000000 0x3f000000 0x3f000000",
        "xachvol 0 2 0 0x00000000 0x3f800000", "xachvolget 0 2",
        "xachvol 0 2 0 0x7fc00000 0x7f800000", "xachvolget 0 2", "xachvol 0 2 0xffffffff 0x3f000000 0x3f000000", "xachvolget 0 1", "xachvolget 0 3",
    ]));
    case(&mut s, "volumes", &vol);

    case(&mut s, "output-matrix", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null",
        "xaoutmatrixget 0 m 2 2",
        "xaoutmatrix 0 m 2 0 0", "xaoutmatrix 0 m 2 1 0 0x3f800000 0", "xaoutmatrix 0 m 2 2 0 0x3f800000 0 0 0x3f800000",
        "xaoutmatrix 0 m 2 3 0 0x3f800000 0 0 0x3f800000 0 0", "xaoutmatrix 0 m 1 1 0 0x3f800000",
        "xaoutmatrix 0 m 1 2 0 0x3f800000 0", "xaoutmatrix 0 m 0 2 0", "xaoutmatrix 0 m 2 2 0xffffffff 0x3f800000 0 0 0x3f800000",
        "xaoutmatrix 0 m 2 2 0 0x40000000 0x7fc00000 0x7f800000 0xbf800000", "xaoutmatrixget 0 m 2 2",
        "xaoutmatrixget 0 m 2 1", "xaoutmatrixget 0 m 2 3", "xaoutmatrixget 0 m 1 2",
    ]));

    case(&mut s, "filter-validation", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 8 0x3f800000 nocb null null",
        "xafilter 0 0 0x00000000 0x3f800000 0", "xafilter 0 0 0x3f800000 0x3f800000 0", "xafilter 0 0 0x3f800001 0x3f800000 0",
        "xafilter 0 0 0xbf800000 0x3f800000 0", "xafilter 0 0 0x7fc00000 0x3f800000 0",
        "xafilter 0 0 0x3f000000 0x00000000 0", "xafilter 0 0 0x3f000000 0x3a000000 0", "xafilter 0 0 0x3f000000 0x3fc00000 0",
        "xafilter 0 0 0x3f000000 0x3fc00001 0", "xafilter 0 0 0x3f000000 0xbf800000 0", "xafilter 0 0 0x3f000000 0x7fc00000 0",
        "xafilter 0 6 0x3f000000 0x3f800000 0", "xafilter 0 5 0x3f000000 0x3f800000 0", "xafilter 0 0 0x3f000000 0x3f800000 0xffffffff",
        "xasrc 1 pcm16s48 0 0x3f800000 nocb null null", "xafilter 1 0 0x3f000000 0x3f800000 0", "xafilterget 1",
    ]));

    case(&mut s, "filter-async", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasub 1 2 48000 0 0 m null",
        "xasrc 0 pcm16s48 8 0x3f800000 nocb v1F null", "xasstart 0 0 0", "xafilterget 0", "xaoutfilterget 0 1",
        "xafilter 0 0 0x3f000000 0x3f800000 0", "xasleep 60", "xafilterget 0",
        "xafilter 0 4 0x3f000000 0x3f800000 0", "xasleep 60", "xafilterget 0",
        "xafilter 0 5 0x3f000000 0x3f800000 0", "xasleep 60", "xafilterget 0",
        "xaoutfilter 0 1 0 0x3f000000 0x3f800000 0", "xasleep 60", "xaoutfilterget 0 1",
        "xasrc 2 pcm16s48 0 0x3f800000 nocb v1 null", "xaoutfilterget 2 1", "xaoutfilter 2 1 0 0x3f000000 0x3f800000 0",
    ]));

    case(&mut s, "effect-chain", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xafxmake 0 eq", "xafxmake 1 echo",
        "xasrc 0 pcm16s48 0 0x3f800000 nocb null null",
        "xachain 0 fx0 1 2", "xafxstate 0 0", "xafxstate 0 1", "xafxstate 0 0xffffffff",
        "xachain 0 fx0+fx1 1 2", "xachain 0 fx0+fx0 1 2", "xachain 0 nullfx 1 2", "xachain 0 xafx 1 2", "xachain 0 empty 1 2",
        "xachain 0 fx0 1 0", "xachain 0 fx0 1 1", "xachain 0 fx0 1 2", "xachain 0 fx0 1 3",
        "xachain 0 null 1 2", "xafxstate 0 0",
    ]));

    case(&mut s, "effect-state-async", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xafxmake 0 eq", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null",
        "xachain 0 fx0 1 2", "xafxstate 0 0", "xasleep 60", "xafxstate 0 0",
        "xafxdisable 0 0 0", "xafxstate 0 0", "xasleep 60", "xafxstate 0 0",
        "xafxenable 0 0 0", "xasleep 60", "xafxstate 0 0",
        "xafxdisable 0 0 1", "xasleep 60", "xafxstate 0 0", "xacommit 1", "xasleep 60", "xafxstate 0 0",
        "xafxenable 0 1 0", "xafxdisable 0 0xffffffff 0", "xafxenable 0 0 0xffffffff",
        "xasrc 1 pcm16s48 0 0x3f800000 nocb null null", "xachain 1 fx0 0 2", "xafxstate 1 0", "xasleep 60", "xafxstate 1 0",
    ]));

    let mut eqvals = Vec::new();
    for center in [200.0f32, 800.0, 2000.0, 10000.0] {
        eqvals.extend([center, 1.0, 1.0]);
    }
    let eqvalid = hexle_floats(&eqvals);
    case(&mut s, "effect-params", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xafxmake 0 eq", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null",
        "xachain 0 fx0 1 2", "xasstart 0 0 0", "xavfxparamget 0 0 48",
        "xavfxparamset 0 0 - 0", "xavfxparamset 0 0 00 0", "xavfxparamget 0 0 48",
        &format!("xavfxparamset 0 0 {eqvalid} 0"), "xavfxparamget 0 0 48", "xasleep 60", "xavfxparamget 0 0 48",
        "xavfxparamget 0 0 0", "xavfxparamget 0 0 1", "xavfxparamget 0 0 47", "xavfxparamget 0 0 49", "xavfxparamget 0 1 48",
    ]));

    case(&mut s, "source-start-state", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 cb null null",
        "xasstate 0 0", "xasstate 0 0x100", "xasstate 0 0xffffffff",
        "xasstart 0 0 0", "xasstart 0 0 0", "xasstart 0 0x20 0", "xasstart 0 0xffffffff 0", "xasstart 0 0 1", "xasstart 0 0 0xffffffff",
        "xasstop 0 0 0", "xasstop 0 0 0", "xasstop 0 0x20 0", "xasstop 0 1 0", "xasstop 0 0xffffffff 0", "xasstop 0 0 0xffffffff",
        "xasflush 0", "xasdisc 0", "xasexitloop 0 0", "xasexitloop 0 0xffffffff",
    ]));

    case(&mut s, "submit-validation", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null",
        "xassubmitnull 0 buffer", "xassubmitnull 0 data",
        "xassubmit 0 0 0 0 0 0 0 0 0", "xassubmit 0 0x40 0 0 0 0 0 0 0",
        "xassubmit 0 0 1 0 0 0 0 0 0", "xassubmit 0 0 2 0 0 0 0 0 0", "xassubmit 0 0 3 0 0 0 0 0 0",
        "xassubmit 0 0 4 0 0 0 0 0 0", "xasflush 0",
        "xassubmit 0 1 4 0 0 0 0 0 0", "xassubmit 0 0x20 4 0 0 0 0 0 0", "xassubmit 0 0x40 4 0 0 0 0 0 0",
        "xassubmit 0 0x80 4 0 0 0 0 0 0", "xassubmit 0 0xffffffff 4 0 0 0 0 0 0", "xasflush 0",
        "xassubmit 0 0 400 99 1 0 0 0 0", "xasflush 0", "xassubmit 0 0 400 100 0 0 0 0 0",
        "xassubmit 0 0 400 101 0 0 0 0 0", "xassubmit 0 0 400 0 101 0 0 0 0", "xassubmit 0 0 400 1 100 0 0 0 0",
        "xassubmit 0 0 400 0 100 0 0 0 0", "xasflush 0",
    ]));

    case(&mut s, "submit-loop", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null",
        "xassubmit 0 0 400 10 50 20 20 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 10 1 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 10 50 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 10 51 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 59 1 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 60 1 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 0 10 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 0 11 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 0 60 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 50 0 0 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 0 20 20 1 0", "xasflush 0",
        "xassubmit 0 0 400 10 0 10 0 1 0", "xasflush 0",
        "xassubmit 0 0 400 0 0 0 100 254 0", "xasflush 0", "xassubmit 0 0 400 0 0 0 100 255 0", "xasflush 0",
        "xassubmit 0 0 400 0 0 0 100 256 0", "xasflush 0",
    ]));

    let mut cap = lines(["xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null"]);
    for i in 1..=66 {
        cap.push(format!("xassubmit 0 0 4 0 0 0 0 0 {i}"));
        if i == 64 || i == 65 {
            cap.push("xasstate 0 0x100".into());
        }
    }
    case(&mut s, "submit-queue-cap", &cap);

    case(&mut s, "frequency", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x40000000 nocb null null", "xasfreqget 0",
        "xasfreq 0 0x00000000 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x3a7fffff 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x3a800000 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x3f000000 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x40000000 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x40000001 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x44800000 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0xbf800000 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x7f800000 0", "xasleep 60", "xasfreqget 0",
        "xasfreq 0 0x7fc00000 0", "xasleep 60", "xasfreqget 0",
        "xasrc 1 pcm16s48 2 0x3f800000 nocb null null", "xasfreqget 1", "xasfreq 1 0x40000000 0", "xasfreqget 1",
    ]));

    case(&mut s, "frequency-opset", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x40000000 nocb null null",
        "xasfreq 0 0x3f000000 1", "xasleep 60", "xasfreqget 0", "xastop", "xasfreqget 0", "xastart", "xasleep 60", "xasfreqget 0",
        "xacommit 1", "xasleep 60", "xasfreqget 0", "xasfreq 0 0x40000000 0xffffffff",
    ]));

    case(&mut s, "source-sample-rate", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 nocb null null",
        "xassamplerate 0 0", "xassamplerate 0 999", "xassamplerate 0 1000", "xavdetails 0",
        "xassamplerate 0 192000", "xavdetails 0", "xassamplerate 0 192001", "xassamplerate 0 200000", "xavdetails 0",
        "xassamplerate 0 200001", "xassamplerate 0 48000", "xavdetails 0",
        "xassubmit 0 0 4 0 0 0 0 0 1", "xassamplerate 0 44100", "xavdetails 0",
    ]));

    case(&mut s, "voice-callback-basic", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 cb null null",
        "xassubmit 0 0x40 4 0 0 0 0 0 1", "xasstart 0 0 0", "xasleep 80", "xacb", "xasstate 0 0x100",
    ]));
    case(&mut s, "voice-callback-noeos", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 cb null null",
        "xassubmit 0 0 4 0 0 0 0 0 1", "xasstart 0 0 0", "xasleep 80", "xacb", "xasstate 0 0x100",
    ]));
    case(&mut s, "voice-callback-loop", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 cb null null",
        "xassubmit 0 0x40 4 0 0 0 1 2 1", "xasstart 0 0 0", "xasleep 80", "xacb", "xasstate 0 0x100",
    ]));
    case(&mut s, "flush-stopped", &lines([
        "xa 0 0xffffffff 0", "xamaster 2 48000 0 0", "xasrc 0 pcm16s48 0 0x3f800000 cb null null",
        "xassubmit 0 0x40 4 0 0 0 0 0 1", "xassubmit 0 0x40 4 0 0 0 0 0 2", "xasstate 0 0x100",
        "xasflush 0", "xasstate 0 0x100", "xasstart 0 0 0", "xasleep 80", "xasstate 0 0x100", "xacb",
    ]));

    case(&mut s, "performance", &lines([
        "xa 0 0xffffffff 0", "xaperf", "xamaster 2 48000 0 0", "xaperf", "xasub 1 2 48000 0 0 m null", "xaperf",
        "xasrc 2 pcm16s48 0 0x3f800000 nocb null null", "xaperf", "xasstart 2 0 0", "xaperf",
        "xasstop 2 0 0", "xaperf", "xasrc 3 pcm16s44 0 0x3f800000 nocb null null", "xaperf", "xasstart 3 0 0", "xaperf",
        "xadestroy 2", "xaperf", "xadestroy 1", "xaperf",
    ]));

    case(&mut s, "xapo-create", &lines([
        "xafxmake 0 meter", "xafxqi 0", "xafxreg 0",
        "xafxmake 1 areverb", "xafxqi 1", "xafxreg 1",
        "xafxmake 2 eq", "xafxqi 2", "xafxreg 2",
        "xafxmake 3 limiter", "xafxqi 3", "xafxreg 3",
        "xafxmake 4 fxreverb", "xafxqi 4", "xafxreg 4",
        "xafxmake 5 echo", "xafxqi 5", "xafxreg 5",
        "xafxmake 6 meterclsid", "xafxmake 6 areverbclsid", "xafxmake 6 zero",
    ]));

    case(&mut s, "xapo-format", &lines([
        "xafxmake 0 meter",
        "xafxfmt 0 in float32s44 float32s44", "xafxfmt 0 out float32s44 float32s44",
        "xafxfmt 0 in float32m44 float32m44", "xafxfmt 0 in float32m44 float32s44", "xafxfmt 0 in float32s44 float32m44",
        "xafxfmt 0 in float32s48 float32s48", "xafxfmt 0 in pcm16s44 float32s44", "xafxfmt 0 out float32m44 float32s44",
        "xafxmake 1 areverb", "xafxfmt 1 in float32m44 float32s44", "xafxfmt 1 out float32m44 float32s44",
        "xafxmake 2 hrtf", "xafxfmt 2 in float32m48 float32s48", "xafxfmt 2 out float32m48 float32s48", "xafxfmt 2 in float32s48 float32s48",
    ]));

    case(&mut s, "xapo-lock-calc", &lines([
        "xafxmake 0 meter", "xafxcalc 0 in 0", "xafxcalc 0 out 0", "xafxcalc 0 in 100", "xafxcalc 0 out 100",
        "xafxlock 0 float32s44 float32s44 100", "xafxcalc 0 in 100", "xafxcalc 0 out 100", "xafxunlock 0",
        "xafxlock 0 pcm16s44 pcm16s44 4", "xafxlock 0 float32m44 float32s44 4", "xafxlock 0 float32s48 float32s48 4", "xafxunlock 0",
        "xafxmake 1 echo", "xafxlock 1 pcm16s44 pcm16s44 4", "xafxunlock 1",
        "xafxmake 2 hrtf", "xafxlock 2 float32m48 float32s48 1024", "xafxcalc 2 in 100", "xafxcalc 2 out 100", "xafxunlock 2",
    ]));

    case(&mut s, "xapo-init-reset", &lines([
        "xafxmake 0 meter", "xafxinit 0 -", "xafxinit 0 00", "xafxinit 0 00000000", "xafxreset 0",
        "xafxmake 1 echo", "xafxinit 1 0000803f", "xafxreset 1",
    ]));

    case(&mut s, "xapo-meter-process", &lines([
        "xafxmake 0 meter", "xafxlock 0 float32s44 float32s44 16",
        "xafxproc 0 4 pattern 1", "xafxmeterlevels 0 2",
        "xafxproc 0 4 silent 1", "xafxmeterlevels 0 2",
        "xafxproc 0 4 pattern 0", "xafxmeterlevels 0 2",
        "xafxreset 0", "xafxmeterlevels 0 2", "xafxunlock 0",
    ]));

    case(&mut s, "xapo-direct-params", &lines([
        "xafxmake 0 eq", "xafxparamget 0 48",
        &format!("xafxparamset 0 {eqvalid}"), "xafxparamget 0 48", "xafxparamset 0 00", "xafxparamget 0 48",
        "xafxmake 1 limiter", "xafxparamget 1 16", "xafxmake 2 fxreverb", "xafxparamget 2 16", "xafxmake 3 echo", "xafxparamget 3 20",
    ]));

    case(&mut s, "createfx-init", &lines([
        "xafxmake 0 echo", "xafxmake 1 echo 0000803f", "xafxmake 2 echo 0000fa43", "xafxmake 3 echo 0000fa44",
        "xafxmake 4 echo 00000000", "xafxmake 5 echo 000080bf", "xafxmake 6 echo 0000c07f", "xafxmake 7 echo 00",
        "xafxmake 0 eq 00000000", "xafxmake 1 limiter 00000000", "xafxmake 2 fxreverb 00000000",
    ]));

    case(&mut s, "hrtf", &lines([
        "xafxmake 0 hrtf", "xafxqi 0", "xafxreg 0", "xahrtfset 0 gain 0x00000000",
        "xafxmake 1 hrtf custom", "xafxqi 1", "xahrtfset 1 gain 0x00000000", "xahrtfset 1 gain 0x3f800000",
        "xahrtfset 1 gain 0x41400000", "xahrtfset 1 gain 0x41400001", "xahrtfset 1 gain 0xc2800000", "xahrtfset 1 gain 0xc2c80000",
        "xahrtfset 1 gain 0x7fc00000", "xahrtfset 1 gain 0x7f800000",
        "xahrtfset 1 env 0", "xahrtfset 1 env 1", "xahrtfset 1 env 2", "xahrtfset 1 env 3", "xahrtfset 1 env 4", "xahrtfset 1 env 0xffffffff",
        "xahrtfset 1 pos 0x00000000 0x00000000 0x00000000", "xahrtfset 1 pos 0x3f800000 0x40000000 0x40400000", "xahrtfset 1 orient",
    ]));

    case(&mut s, "hrtf-init-variants", &lines([
        "xafxmake 0 hrtf natural", "xafxmake 1 hrtf custom", "xafxmake 2 hrtf baddecay", "xafxmake 3 hrtf cardioid",
        "xafxmake 4 hrtf cone", "xafxmake 5 hrtf baddir", "xafxmake 6 hrtf null",
    ]));

    s
}
