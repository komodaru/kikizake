//! The d3d11dxgi suite's case generator: what a Direct3D 11 device shares with other devices and
//! with the screen, and the order its work lands in (SPEC.md "Direct3D 11 and DXGI"). DXVK 3.2's
//! fixes (2026-11-26: frame statistics from present timing, stale back buffers with incremental
//! presentation, render target clears of shared images, D3D11 uploads, target-independent
//! rasterization with single-sampled targets, the device context of GDI surfaces) named the
//! behaviors; every answer here is Windows'.
use super::d3ddraw::{begin, color, vertex, Prog};
use super::*;

/// float bits of a clear color
fn fcolor(c: [f32; 4]) -> String {
    c.iter().map(|v| format!("{:#x}", v.to_bits())).collect::<Vec<_>>().join(" ")
}

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// D3D11_MAP
const MAPS: [u32; 7] = [0, 1, 2, 3, 4, 5, 6];
/// D3D11_MAP_FLAG_DO_NOT_WAIT
const DO_NOT_WAIT: u32 = 0x10_0000;
/// D3D11_RESOURCE_MISC_FLAG: SHARED, SHARED_KEYEDMUTEX, GDI_COMPATIBLE, SHARED_NTHANDLE
const SHARED: u32 = 2;
const KEYED: u32 = 0x100;
const GDI: u32 = 0x200;
const NTHANDLE: u32 = 0x800;
/// GENERIC_ALL, DXGI_SHARED_RESOURCE_READ | WRITE
const GENERIC_ALL: u32 = 0x1000_0000;
const SHARED_RW: u32 = 0x8000_0001;

pub fn d3d11dxgi() -> String {
    let mut s = String::from("# gpu\n# kikizake suite d3d11dxgi: Direct3D 11 with DXGI: maps, deferred contexts, shared resources, GDI surfaces, forced sample counts, swap chains and display modes (SPEC.md). Made by `kikizake gen d3d11dxgi`.\n");
    let dev = "device11";
    writeln!(s, "case threading\n{dev}\ndeferred threading\nend");
    maps(&mut s, dev);
    deferred(&mut s, dev);
    sharing(&mut s, dev);
    gdi(&mut s, dev);
    forced(&mut s, dev);
    chains(&mut s, dev);
    modes(&mut s, dev);
    s
}

/// buf <slot> <bytes> <usage> <bind> <cpu> <misc> <stride>
fn buf(s: &mut String, slot: u32, bytes: u32, usage: u32, bind: u32, cpu: u32) {
    writeln!(s, "buf {slot} {bytes} {usage} {bind} {cpu:#x} 0 0");
}

fn maps(s: &mut String, dev: &str) {
    // every map type on each usage of a buffer, with and without DO_NOT_WAIT, then what it holds
    // (a DISCARD gives a buffer of undefined bytes: each map writes all 64)
    let kinds: [(&str, u32, u32, u32); 5] = [
        ("default", 0, 1, 0),
        ("dynamic", 2, 1, 0x10000),
        ("staging-r", 3, 0, 0x20000),
        ("staging-w", 3, 0, 0x10000),
        ("staging-rw", 3, 0, 0x30000),
    ];
    for (name, usage, bind, cpu) in kinds {
        for t in MAPS {
            for flags in [0, DO_NOT_WAIT, 1] {
                writeln!(s, "case map-{name}-{t}-{flags:x}\n{dev}");
                buf(s, 0, 64, usage, bind, cpu);
                writeln!(s, "map 0 0 {t} {flags:#x} 7 0 64");
                if usage != 3 || cpu & 0x20000 != 0 {
                    writeln!(s, "map 0 0 1 0 0 0 32");
                }
                writeln!(s, "read 0 0 32 1 1\nend");
            }
        }
    }
    // a subresource past the buffer's one, a mapped resource mapped again, a texture's rows
    writeln!(s, "case map-sub-1\n{dev}");
    buf(s, 0, 64, 2, 1, 0x10000);
    writeln!(s, "map 0 1 4 0 7 0 16\nend");
    writeln!(s, "case map-tex-dynamic\n{dev}\ntex 0 2 4 1 1 1 28 2 8 0x10000 0 1 0\nmap 0 0 4 0 9 0 16\nread 0 0 16 1 1\nend");
    writeln!(s, "case map-tex-dynamic-nooverwrite\n{dev}\ntex 0 2 4 4 1 1 28 2 8 0x10000 0 1 0\nmap 0 0 5 0 9 0 16\nend");
    writeln!(s, "case map-tex-staging-mip1\n{dev}\ntex 0 2 4 4 1 2 28 3 0 0x30000 0 1 0\nmap 0 1 3 0 9 0 8\nmap 0 1 1 0 0 0 8\nread 0 1 8 2 1\nend");
    // the order of discards, no-overwrite writes, updates and copies into one buffer
    for (i, seq) in ORDER.iter().enumerate() {
        writeln!(s, "case order-{i}\n{dev}");
        buf(s, 0, 64, 2, 1, 0x10000);
        buf(s, 1, 64, 0, 1, 0);
        buf(s, 2, 64, 0, 1, 0);
        for l in *seq {
            writeln!(s, "{l}");
        }
        writeln!(s, "read 1 0 64 1 1\nread 2 0 64 1 1\nend");
    }
}

/// sequences on a dynamic buffer 0 and default buffers 1 and 2 (64 bytes each); each DISCARD
/// writes the whole buffer (what it gives is undefined) and no NO_OVERWRITE write touches bytes a
/// copy before it reads ("D3D11_MAP": the application promises not to)
const ORDER: &[&[&str]] = &[
    &["map 0 0 4 0 1 0 64", "copysub 1 0 0 0 0 0 0 0 0 0 16 1 1", "map 0 0 5 0 2 16 16", "copy 2 0"],
    &["map 0 0 4 0 1 0 64", "map 0 0 5 0 2 0 8", "copy 1 0", "map 0 0 4 0 3 0 64", "copy 2 0"],
    &["map 0 0 5 0 2 0 8", "copy 1 0"],
    &["map 0 0 4 0 1 0 64", "copy 1 0", "map 0 0 4 0 2 0 64", "copy 2 0"],
    &["update 1 0 5 0 0", "copy 2 1", "update 1 0 6 0 0 8 0 0 24 1 1", "copysub 2 0 32 0 0 1 0 0 0 0 16 1 1"],
    &["update 1 0 5 0 0", "copysub 1 0 8 0 0 1 0 0 0 0 32 1 1", "copy 2 1"],
    &["update 1 0 5 0 0", "update 2 0 6 0 0", "copy 1 2", "update 2 0 7 0 0 0 0 0 16 1 1"],
    &["map 0 0 4 0 1 0 64", "copysub 1 0 0 0 0 0 0 0 0 0 32 1 1", "map 0 0 5 0 4 32 32", "copysub 1 0 32 0 0 0 0 32 0 0 64 1 1", "copy 2 0"],
];

fn deferred(s: &mut String, dev: &str) {
    // which maps a deferred context takes, on each buffer usage
    for (name, usage, bind, cpu) in [("dynamic", 2, 1, 0x10000), ("staging", 3, 0, 0x30000), ("default", 0, 1, 0)] {
        for t in MAPS {
            writeln!(s, "case deferred-map-{name}-{t}\n{dev}");
            buf(s, 0, 64, usage, bind, cpu);
            writeln!(s, "deferred begin\nmap 0 0 {t} 0 7 0 64\nmap 0 0 5 0 8 16 16\ndeferred finish 0 0\ndeferred exec 0 0\nread 0 0 64 1 1\nend");
        }
    }
    // a read on the deferred context; finishing twice; executing a list twice; a list that was
    // never finished
    writeln!(s, "case deferred-read\n{dev}");
    buf(s, 0, 64, 0, 1, 0);
    writeln!(s, "deferred begin\nread 0 0 16 1 1\ndeferred finish 0 0\nend");
    writeln!(s, "case deferred-nolist\n{dev}\ndeferred exec 1 0\ndeferred finish 1 0\nend");
    // when what a list does lands: before and after the immediate context's own work, twice
    for (i, seq) in DEFERRED.iter().enumerate() {
        writeln!(s, "case deferred-order-{i}\n{dev}");
        buf(s, 0, 64, 2, 1, 0x10000);
        buf(s, 1, 64, 0, 1, 0);
        buf(s, 2, 64, 0, 1, 0);
        writeln!(s, "tex 3 2 4 4 1 1 28 0 0x28 0 0 1 0\nrtv 0 3 nodesc");
        for l in *seq {
            writeln!(s, "{l}");
        }
        writeln!(s, "read 1 0 64 1 1\nread 2 0 64 1 1\nread 3 0 16 4 1\nend");
    }
}

/// deferred lists on a dynamic buffer 0, default buffers 1 and 2 and a 4x4 render target 3 (view 0)
const DEFERRED: &[&[&str]] = &[
    &["deferred begin", "update 1 0 5 0 0", "copy 2 1", "deferred finish 0 0", "update 1 0 6 0 0", "deferred exec 0 0"],
    &["deferred begin", "update 1 0 5 0 0 8 0 0 24 1 1", "deferred finish 0 0", "deferred exec 0 0", "copy 2 1"],
    &["deferred begin", "map 0 0 4 0 1 0 64", "copy 1 0", "deferred finish 0 0", "map 0 0 4 0 2 0 64", "copy 2 0", "deferred exec 0 0"],
    &["deferred begin", "map 0 0 4 0 1 0 64", "copy 1 0", "deferred finish 0 0", "deferred exec 0 0", "copy 2 0", "deferred exec 0 0"],
    &["deferred begin", "map 0 0 4 0 1 0 64", "map 0 0 5 0 2 32 32", "copy 1 0", "deferred finish 0 0", "deferred exec 0 0"],
    &["deferred begin", "clear 0 0x3f800000 0 0 0x3f800000", "deferred finish 0 0", "clear 0 0 0x3f800000 0 0x3f800000", "copy 2 1", "deferred exec 0 0"],
    &["deferred begin", "update 1 0 5 0 0", "deferred finish 0 0", "deferred begin", "copy 2 1", "deferred finish 1 0", "deferred exec 1 0", "deferred exec 0 0"],
    &["deferred begin", "update 1 0 5 0 0 4 0 0 12 1 1", "update 1 0 6 0 0 40 0 0 44 1 1", "deferred finish 0 1", "deferred exec 0 1", "copy 2 1"],
];

/// tex <slot> 2D w x h R8G8B8A8_UNORM, default usage, render target and shader resource, misc
fn shared_tex(s: &mut String, slot: u32, w: u32, h: u32, misc: u32) {
    writeln!(s, "tex {slot} 2 {w} {h} 1 1 28 0 0x28 0 {misc:#x} 1 0");
}

fn sharing(s: &mut String, dev: &str) {
    // which textures may be shared: the misc flags with usages, binds, formats, mips, arrays and
    // samples
    let miscs = [SHARED, KEYED, SHARED | KEYED, SHARED | NTHANDLE, KEYED | NTHANDLE, NTHANDLE, SHARED | GDI, KEYED | GDI, SHARED | 0x4];
    let descs: [(&str, &str); 10] = [
        ("plain", "2 4 4 1 1 28 0 0x28 0"),
        ("bgra", "2 4 4 1 1 87 0 0x28 0"),
        ("mips", "2 4 4 1 3 28 0 0x28 0"),
        ("array", "2 4 4 2 1 28 0 0x28 0"),
        ("bc1", "2 4 4 1 1 71 0 8 0"),
        ("depth", "2 4 4 1 1 45 0 0x40 0"),
        ("srv", "2 4 4 1 1 28 0 8 0"),
        ("dynamic", "2 4 4 1 1 28 2 8 0x10000"),
        ("staging", "2 4 4 1 1 28 3 0 0x30000"),
        ("float", "2 4 4 1 1 10 0 0x28 0"),
    ];
    for (name, d) in descs {
        for m in miscs {
            writeln!(s, "case sharetex-{name}-{m:x}\n{dev}\ntex 0 {d} {m:#x} 1 0\nend");
        }
    }
    for m in miscs {
        writeln!(s, "case sharetex-ms4-{m:x}\n{dev}\ntex 0 2 4 4 1 1 28 0 0x20 0 {m:#x} 4 0\nend");
        writeln!(s, "case sharebuf-{m:x}\n{dev}\nbuf 0 64 0 0x28 0 {m:#x} 0\nend");
    }
    // the handles each kind gives, and the opens they allow
    for (name, misc) in [("none", 0), ("shared", SHARED), ("keyed", KEYED), ("nt", SHARED | NTHANDLE), ("ntkeyed", KEYED | NTHANDLE)] {
        for (h, arg) in [("kmt", "kmt".to_string()), ("nt", format!("nt {GENERIC_ALL:#x}")), ("ntrw", format!("nt {SHARED_RW:#x}")), ("nt0", "nt 0".to_string())] {
            for side in ["a", "b"] {
                let kind = if h == "kmt" { "kmt" } else { "nt" };
                writeln!(s, "case share-{name}-{h}-{side}\n{dev}\ndevice11b");
                shared_tex(s, 0, 4, 4, misc);
                writeln!(s, "share 0 {arg}\nopen 1 0 {kind} {side}\nend");
            }
        }
    }
    // opening a handle as the other kind, twice, and on a device that already has it open
    writeln!(s, "case share-open-twice\n{dev}");
    shared_tex(s, 0, 4, 4, SHARED);
    writeln!(s, "share 0 kmt\nopen 1 0 kmt a\nopen 2 0 kmt a\nshare 1 kmt\nend");
    writeln!(s, "case share-kmt-as-nt\n{dev}");
    shared_tex(s, 0, 4, 4, SHARED);
    writeln!(s, "share 0 kmt\nopen 1 0 nt a\nend");
    writeln!(s, "case share-nt-as-kmt\n{dev}");
    shared_tex(s, 0, 4, 4, SHARED | NTHANDLE);
    writeln!(s, "share 0 nt {GENERIC_ALL:#x}\nopen 1 0 kmt a\nend");
    // clears through one device's view of a shared texture, read through the other's
    for (i, (misc, lines)) in SHARED_CLEARS.iter().enumerate() {
        writeln!(s, "case shared-clear-{i}\n{dev}\ndevice11b");
        shared_tex(s, 0, 4, 4, *misc);
        let kind = if misc & NTHANDLE != 0 { format!("nt {GENERIC_ALL:#x}") } else { "kmt".to_string() };
        let open = if misc & NTHANDLE != 0 { "nt" } else { "kmt" };
        writeln!(s, "share 0 {kind}\nopen 1 0 {open} b\nrtv 0 0 nodesc\nrtv 1 1 nodesc");
        for l in *lines {
            let l = l.replace("RED", &fcolor(RED)).replace("GREEN", &fcolor(GREEN)).replace("BLUE", &fcolor(BLUE));
            writeln!(s, "{l}");
        }
        writeln!(s, "finish\nread 0 0 16 4 1\nread 1 0 16 4 1\nend");
    }
    // keyed mutexes: which keys acquire, the timeouts, releasing what is not held
    for (i, lines) in KEYED_SEQS.iter().enumerate() {
        writeln!(s, "case keyed-{i}\n{dev}\ndevice11b");
        shared_tex(s, 0, 4, 4, KEYED);
        writeln!(s, "share 0 kmt\nopen 1 0 kmt b");
        for l in *lines {
            writeln!(s, "{l}");
        }
        writeln!(s, "end");
    }
    writeln!(s, "case keyed-none\n{dev}");
    shared_tex(s, 0, 4, 4, SHARED);
    writeln!(s, "km 0 acquire 0 0\nkm 0 release 0\nend");
}

/// shared texture 0 (view 0) on the case's device, opened as 1 (view 1) on the second device
const SHARED_CLEARS: &[(u32, &[&str])] = &[
    (SHARED, &["clear 0 RED"]),
    (SHARED, &["clear 1 GREEN"]),
    (SHARED, &["clear 0 RED", "finish", "clear 1 GREEN"]),
    (SHARED, &["clear 1 GREEN", "finish", "clear 0 RED"]),
    (SHARED | NTHANDLE, &["clear 0 BLUE"]),
    (SHARED | NTHANDLE, &["clear 1 RED"]),
    (KEYED, &["km 0 acquire 0 0", "clear 0 RED", "km 0 release 1", "km 1 acquire 1 0", "clear 1 GREEN", "km 1 release 2", "km 0 acquire 2 0"]),
    (KEYED, &["clear 0 RED"]),
    (KEYED, &["km 0 acquire 0 0", "clear 0 RED", "km 0 release 1", "clear 1 GREEN"]),
    (KEYED, &["km 1 acquire 0 0", "clear 1 BLUE", "km 1 release 0", "km 0 acquire 0 0"]),
    (KEYED | NTHANDLE, &["km 0 acquire 0 0", "clear 0 GREEN", "km 0 release 3", "km 1 acquire 3 0"]),
];

/// keyed mutex lines on texture 0 (the case's device) and 1 (the second device's open of it)
const KEYED_SEQS: &[&[&str]] = &[
    &["km 0 acquire 0 0", "km 0 release 0"],
    &["km 0 acquire 1 0"],
    &["km 0 acquire 0 0", "km 0 acquire 0 0"],
    &["km 0 release 0"],
    &["km 0 acquire 0 0", "km 1 acquire 0 0"],
    &["km 0 acquire 0 0", "km 0 release 5", "km 1 acquire 0 0", "km 1 acquire 5 0"],
    &["km 0 acquire 0 0", "km 0 release 0", "km 1 acquire 0 0", "km 1 release 7", "km 0 acquire 7 0", "km 0 release 0xffffffff", "km 1 acquire 0xffffffff 0"],
    &["km 0 acquire 0 0", "km 0 release 1", "km 0 acquire 1 0", "km 0 release 2", "km 1 acquire 2 0"],
    &["km 1 acquire 0 0", "km 1 release 4", "km 0 acquire 0 0", "km 0 acquire 4 0"],
    &["km 0 acquire 0 0xffffffff", "km 0 release 0", "km 1 acquire 0 1"],
];

fn gdi(s: &mut String, dev: &str) {
    // which textures give a DC: GDI_COMPATIBLE on formats, binds, mips, arrays, usages
    let descs: [(&str, &str); 9] = [
        ("bgra", "2 8 8 1 1 87 0 0x20 0"),
        ("bgra-srgb", "2 8 8 1 1 91 0 0x20 0"),
        ("bgrx", "2 8 8 1 1 88 0 0x20 0"),
        ("rgba", "2 8 8 1 1 28 0 0x20 0"),
        ("bgra-srv", "2 8 8 1 1 87 0 8 0"),
        ("bgra-mips", "2 8 8 1 2 87 0 0x28 0"),
        ("bgra-array", "2 8 8 2 1 87 0 0x28 0"),
        ("bgra-typeless", "2 8 8 1 1 90 0 0x20 0"),
        ("bgra-staging", "2 8 8 1 1 87 3 0 0x30000"),
    ];
    for (name, d) in descs {
        writeln!(s, "case gditex-{name}\n{dev}\ntex 0 {d} {GDI:#x} 1 0\ngetdc 0 0\nreleasedc 0\nend");
    }
    writeln!(s, "case gditex-ms4\n{dev}\ntex 0 2 8 8 1 1 87 0 0x20 0 {GDI:#x} 4 0\nend");
    // what GDI's fill leaves in the texture (the alpha byte), with and without discard, a clear
    // before, the dirty rect at release, and the calls out of order
    let bgra = |s: &mut String| writeln!(s, "tex 0 2 8 8 1 1 87 0 0x28 0 {GDI:#x} 1 0\nrtv 0 0 nodesc");
    for (i, lines) in GDI_SEQS.iter().enumerate() {
        writeln!(s, "case gdi-{i}\n{dev}");
        bgra(s);
        for l in *lines {
            let l = l.replace("RED", &fcolor(RED)).replace("BLUE", &fcolor(BLUE));
            writeln!(s, "{l}");
        }
        writeln!(s, "read 0 0 32 8 1\nend");
    }
    writeln!(s, "case gdi-plain\n{dev}\ntex 0 2 8 8 1 1 87 0 0x20 0 0 1 0\ngetdc 0 0\nend");
}

/// on an 8x8 GDI-compatible B8G8R8A8 texture 0 (view 0)
const GDI_SEQS: &[&[&str]] = &[
    &["getdc 0 0", "gdifill 1 1 5 4 #ff8000", "releasedc 0"],
    &["clear 0 RED", "getdc 0 0", "gdifill 2 2 6 6 #0000ff", "releasedc 0"],
    &["clear 0 RED", "getdc 0 1", "gdifill 2 2 6 6 #0000ff", "releasedc 0"],
    &["clear 0 BLUE", "getdc 0 0", "gdifill 0 0 8 8 #102030", "releasedc 0 1 1 3 3"],
    &["getdc 0 0", "getdc 0 0", "releasedc 0", "releasedc 0"],
    &["releasedc 0"],
    &["getdc 0 0", "clear 0 RED", "gdifill 0 0 2 2 #00ff00", "releasedc 0"],
    &["getdc 0 0", "gdifill 0 0 8 8 #ffffff", "releasedc 0", "clear 0 BLUE", "getdc 0 0", "gdifill 4 4 8 8 #000000", "releasedc 0"],
];

fn forced(s: &mut String, dev: &str) {
    // which forced sample counts a rasterizer state takes, with multisampling and lines
    for n in [0, 1, 2, 3, 4, 5, 8, 16, 17, 32] {
        for (ms, aa) in [(0, 0), (1, 0), (0, 1)] {
            writeln!(s, "case rast1-{n}-{ms}{aa}\n{dev}\nrast1 3 1 0 0 0 0 1 0 {ms} {aa} {n}\nend");
        }
    }
    writeln!(s, "case rast1-bias\n{dev}\nrast1 3 1 0 5 0 0 1 0 0 0 4\nend");
    writeln!(s, "case rast1-wire\n{dev}\nrast1 2 1 0 0 0 0 1 0 0 0 4\nend");
    // triangles on a single-sampled target with each forced count: which pixels the coverage of
    // the forced pattern lights
    let mut r = XorShift32::new(0xd11d_7150);
    let coord = |r: &mut XorShift32| f32::from(r.small(-2, 18)) + f32::from(r.small(0, 255)) / 256.0;
    for i in 0..24u32 {
        let tris: Vec<[(f32, f32); 3]> = (0..r.range(1, 3)).map(|_| [(coord(&mut r), coord(&mut r)), (coord(&mut r), coord(&mut r)), (coord(&mut r), coord(&mut r))]).collect();
        for n in [0, 1, 2, 4, 8, 16] {
            begin(s, dev, &format!("tir-{i}-{n}"), 16, 16, 28, Prog::Ps);
            writeln!(s, "rast1 3 1 0 0 0 0 1 0 0 0 {n}");
            for (t, tri) in (0u32..).zip(&tris) {
                for &(x, y) in tri {
                    vertex(s, x, y, 0.5, color(i.wrapping_mul(5).wrapping_add(t)), 16.0, 16.0);
                }
            }
            writeln!(s, "draw 4 {} 32\nread 0 0 64 16 1\nend", tris.iter().flatten().count());
        }
    }
    // thin slivers between sample positions: lit by some patterns and not others
    for ((i, c), tri) in (0..).zip(90u32..).zip([[(2.1, 1.0), (2.4, 15.0), (2.15, 15.0)], [(1.0, 7.3), (15.0, 7.6), (15.0, 7.35)], [(0.0, 0.0), (16.0, 1.0), (16.0, 1.2)], [(8.0, 8.0), (8.3, 8.0), (8.0, 8.3)]]) {
        for n in [0, 1, 2, 4, 8, 16] {
            begin(s, dev, &format!("tir-sliver-{i}-{n}"), 16, 16, 28, Prog::Ps);
            writeln!(s, "rast1 3 1 0 0 0 0 1 0 0 0 {n}");
            for (x, y) in tri {
                vertex(s, x, y, 0.5, color(c), 16.0, 16.0);
            }
            writeln!(s, "draw 4 3 32\nread 0 0 64 16 1\nend");
        }
    }
}

/// sc11 <w> <h> <format> <stereo> <samples> <quality> <usage> <buffers> <scaling> <effect> <alpha> <flags>
fn chain(s: &mut String, w: u32, h: u32, fmt: u32, samples: u32, buffers: u32, scaling: u32, effect: u32, alpha: u32, flags: u32) {
    writeln!(s, "sc11 {w} {h} {fmt} 0 {samples} 0 0x20 {buffers} {scaling} {effect} {alpha} {flags:#x}");
}

fn chains(s: &mut String, dev: &str) {
    // the descriptions each swap effect takes on a Direct3D 11 device
    for effect in [0, 1, 2, 3, 4, 5] {
        for buffers in [0, 1, 2, 3, 16, 17] {
            writeln!(s, "case sc11-buffers-{effect}-{buffers}\n{dev}");
            chain(s, 0, 0, 87, 1, buffers, 0, effect, 0, 0);
            writeln!(s, "end");
        }
        for fmt in [87, 28, 24, 10, 29, 91, 2, 85, 0] {
            writeln!(s, "case sc11-format-{effect}-{fmt}\n{dev}");
            chain(s, 16, 16, fmt, 1, 2, 0, effect, 0, 0);
            writeln!(s, "end");
        }
        for samples in [2, 4, 8] {
            writeln!(s, "case sc11-samples-{effect}-{samples}\n{dev}");
            chain(s, 16, 16, 87, samples, 2, 0, effect, 0, 0);
            writeln!(s, "end");
        }
        for scaling in [1, 2, 3] {
            writeln!(s, "case sc11-scaling-{effect}-{scaling}\n{dev}");
            chain(s, 16, 16, 87, 1, 2, scaling, effect, 0, 0);
            writeln!(s, "end");
        }
        for alpha in [1, 2, 3, 4] {
            writeln!(s, "case sc11-alpha-{effect}-{alpha}\n{dev}");
            chain(s, 16, 16, 87, 1, 2, 0, effect, alpha, 0);
            writeln!(s, "end");
        }
        for flags in [1, 2, 4, 0x40, 0x200, 0x800, 0x1000] {
            writeln!(s, "case sc11-flags-{effect}-{flags:x}\n{dev}");
            chain(s, 16, 16, 87, 1, 2, 0, effect, 0, flags);
            writeln!(s, "end");
        }
    }
    // the buffers GetBuffer gives (the index each flip-model present moves to)
    for (effect, buffers) in [(0, 1), (0, 2), (1, 1), (1, 3), (3, 2), (3, 3), (4, 2), (4, 3)] {
        writeln!(s, "case sc11-getbuffer-{effect}-{buffers}\n{dev}");
        chain(s, 16, 16, 87, 1, buffers, 0, effect, 0, 0);
        for i in 0..=buffers {
            writeln!(s, "sc11buf {i} {i}");
        }
        writeln!(s, "sc11present 0 0\nsc11buf 0 0\nend");
    }
    // the present count and frame statistics: before any present, after presents, TEST, and
    // DO_NOT_SEQUENCE
    for (effect, buffers) in [(0, 1), (1, 2), (3, 2), (4, 2)] {
        writeln!(s, "case sc11-count-{effect}\n{dev}");
        chain(s, 16, 16, 87, 1, buffers, 0, effect, 0, 0);
        writeln!(s, "sc11count\nsc11stats\nsc11present 0 0\nsc11count\nsc11present 1 0\nsc11count\nsc11present 0 1\nsc11count\nsc11present 0 2\nsc11count\nsc11present 0 0\nsc11count\nend");
        for (sync, flags) in [(0, 0), (1, 0), (4, 0), (5, 0), (0, 4), (0, 8), (0, 0x10), (0, 0x20), (0, 0x40), (0, 0x200), (0, 0x400)] {
            writeln!(s, "case sc11-present-{effect}-{sync}-{flags:x}\n{dev}");
            chain(s, 16, 16, 87, 1, buffers, 0, effect, 0, 0);
            writeln!(s, "sc11present {sync} {flags:#x}\nsc11count\nend");
        }
    }
    // what a back buffer holds after presents: each frame cleared to its own color and read back
    // after each present (DXVK 3.2: stale back buffers with incremental presentation)
    for (effect, buffers) in [(0, 1), (0, 2), (1, 1), (1, 2), (3, 2), (3, 3), (4, 2), (4, 3)] {
        writeln!(s, "case sc11-contents-{effect}-{buffers}\n{dev}");
        chain(s, 4, 4, 87, 1, buffers, 0, effect, 0, 0);
        writeln!(s, "sc11buf 0 0\nrtv 0 0 nodesc\nread 0 0 16 4 1");
        for c in [RED, GREEN, BLUE] {
            writeln!(s, "clear 0 {}\nsc11present 0 0\nread 0 0 16 4 1", fcolor(c));
        }
        writeln!(s, "sc11present 0 0\nread 0 0 16 4 1\nend");
    }
    // incremental presentation: each frame writes only its dirty rects (UpdateSubresource) and
    // presents them with Present1; the buffers read back show what DXGI carries over
    for (i, (effect, buffers, frames)) in DIRTY.iter().enumerate() {
        writeln!(s, "case sc11-dirty-{i}\n{dev}");
        chain(s, 8, 8, 87, 1, *buffers, 0, *effect, 0, 0);
        writeln!(s, "sc11buf 0 0\nrtv 0 0 nodesc");
        // (each frame's rects take seeds from 40 + 8k on)
        for (base, f) in (40usize..).step_by(8).zip(frames.iter()) {
            match f {
                Frame::Full(c) => writeln!(s, "clear 0 {}\nsc11present1 0 0 0 0 0 0 0 0 0 0", fcolor(*c)),
                Frame::Rects(rects) => {
                    for (seed, r) in (base..).zip(rects.iter()) {
                        writeln!(s, "update 0 0 {seed} 32 0 {} {} 0 {} {} 1", r[0], r[1], r[2], r[3]);
                    }
                    let list: Vec<String> = rects.iter().map(|r| format!("{} {} {} {}", r[0], r[1], r[2], r[3])).collect();
                    writeln!(s, "sc11present1 0 0 0 0 0 0 0 0 0 {} {}", rects.len(), list.join(" "));
                }
                Frame::Scroll(r, dx, dy, rects) => {
                    // (the dirty rects written first, as a Rects frame's)
                    for (seed, d) in (base..).zip(rects.iter()) {
                        writeln!(s, "update 0 0 {seed} 32 0 {} {} 0 {} {} 1", d[0], d[1], d[2], d[3]);
                    }
                    let list: Vec<String> = rects.iter().map(|d| format!(" {} {} {} {}", d[0], d[1], d[2], d[3])).collect();
                    writeln!(s, "sc11present1 0 0 1 {} {} {} {} {dx} {dy} {}{}", r[0], r[1], r[2], r[3], rects.len(), list.concat())
                }
            }
            writeln!(s, "read 0 0 32 8 1");
        }
        writeln!(s, "end");
    }
    // resizing, the containing output, full screen and the target size
    for (i, args) in ["0 0 0 0 0", "0 8 8 0 0", "3 0 0 0 0", "0 0 0 28 0", "1 0 0 0 0", "17 0 0 0 0", "0 0 0 29 0", "0 0 0 0 2", "0 0 0 0 0x40", "0 0 0 0 0x800"].iter().enumerate() {
        for (effect, buffers) in [(1, 2), (3, 2)] {
            writeln!(s, "case sc11-resize-{effect}-{i}\n{dev}");
            chain(s, 16, 16, 87, 1, buffers, 0, effect, 0, 0);
            writeln!(s, "sc11buf 0 0\nsc11resize {args}\nsc11buf 0 0\nend");
        }
    }
    for (effect, buffers) in [(0, 1), (3, 2)] {
        writeln!(s, "case sc11-screen-{effect}\n{dev}");
        chain(s, 16, 16, 87, 1, buffers, 0, effect, 0, 2);
        writeln!(s, "sc11output\nsc11full 1\nsc11full 0\nsc11target 64 64 60 1 87\nsc11target 0 0 0 0 0\nsc11target 32 32 0 0 0\nend");
    }
}

/// a frame of an incremental-presentation case
enum Frame {
    /// clear the whole buffer to the color, Present1 without rects
    Full([f32; 4]),
    /// write xorshift32 bytes into each rect (left top right bottom), present them as dirty rects
    Rects(&'static [[u32; 4]]),
    /// Present1 with the scroll rect and offset, and dirty rects written as a Rects frame's
    Scroll([u32; 4], i32, i32, &'static [[u32; 4]]),
}

const DIRTY: &[(u32, u32, &[Frame])] = &[
    (3, 2, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 4, 4]]), Frame::Rects(&[[4, 4, 8, 8]]), Frame::Rects(&[[2, 2, 6, 6]])]),
    (3, 3, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 2, 8]]), Frame::Rects(&[[6, 0, 8, 8]]), Frame::Rects(&[[0, 0, 8, 1], [0, 7, 8, 8]]), Frame::Rects(&[[3, 3, 5, 5]])]),
    (3, 2, &[Frame::Full(GREEN), Frame::Full(BLUE), Frame::Rects(&[[1, 1, 3, 3]]), Frame::Full(RED), Frame::Rects(&[[5, 5, 7, 7]])]),
    (3, 2, &[Frame::Rects(&[[0, 0, 4, 4]])]),
    (3, 2, &[Frame::Full(RED), Frame::Scroll([0, 0, 8, 4], 0, 4, &[[0, 0, 8, 4]]), Frame::Rects(&[[0, 0, 8, 2]])]),
    (4, 2, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 4, 4]])]),
    (1, 2, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 4, 4]]), Frame::Rects(&[[4, 4, 8, 8]])]),
    (0, 1, &[Frame::Full(GREEN), Frame::Rects(&[[2, 2, 4, 4]])]),
    // scrolls whose source is inside the buffer (D3DSYNC.PRESENT1.SCROLL): without dirty rects,
    // new rows above a downward scroll, sideways on three buffers, upward over its own source,
    // a dirty rect inside the scrolled one, and on a bitblt SEQUENTIAL chain
    (3, 2, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 8, 8]]), Frame::Scroll([0, 4, 8, 8], 0, 4, &[])]),
    (3, 2, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 8, 8]]), Frame::Scroll([0, 4, 8, 8], 0, 4, &[[0, 0, 8, 4]])]),
    (3, 3, &[Frame::Full(GREEN), Frame::Rects(&[[0, 0, 8, 8]]), Frame::Scroll([2, 0, 8, 8], 2, 0, &[[0, 0, 2, 8]]), Frame::Rects(&[[3, 3, 5, 5]])]),
    (3, 2, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 8, 8]]), Frame::Scroll([0, 0, 8, 6], 0, -2, &[[0, 6, 8, 8]])]),
    (3, 2, &[Frame::Full(BLUE), Frame::Rects(&[[0, 0, 8, 8]]), Frame::Scroll([0, 2, 8, 8], 0, 2, &[[0, 4, 8, 6]])]),
    (1, 2, &[Frame::Full(RED), Frame::Rects(&[[0, 0, 8, 8]]), Frame::Scroll([0, 4, 8, 8], 0, 4, &[[0, 0, 8, 4]])]),
    // a bitblt SEQUENTIAL chain's first present partial
    (1, 2, &[Frame::Rects(&[[0, 0, 4, 4]])]),
];

fn modes(s: &mut String, dev: &str) {
    // the first output's display modes (Microsoft Basic Display Adapter on the windows-2025
    // runner) and FindClosestMatchingMode's choices among them
    for (fmt, flags) in [(87, 0), (28, 0), (87, 1), (87, 2), (24, 0), (10, 0), (2, 0), (0, 0), (91, 0), (29, 0), (88, 0), (85, 0), (86, 0), (11, 0), (25, 0), (89, 0), (87, 4), (87, 3)] {
        writeln!(s, "case modes-{fmt}-{flags}\n{dev}\nmodes {fmt} {flags}\nend");
    }
    let wants = [
        "1024 768 60 1 87 0 0", "1024 768 0 0 87 0 0", "1000 700 0 0 87 0 0", "1030 770 0 0 87 0 0", "1 1 0 0 87 0 0",
        "100000 100000 0 0 87 0 0", "1024 768 75 1 87 0 0", "1024 768 59 1 87 0 0", "1024 768 60000 1001 87 0 0", "1024 768 1 0 87 0 0",
        "1024 768 0 1 87 0 0", "0 0 60 1 87 0 0", "1024 0 0 0 87 0 0", "0 768 0 0 87 0 0", "0 0 0 0 87 0 0",
        "1024 768 0 0 0 0 0", "1024 768 0 0 28 0 0", "1024 768 0 0 24 0 0", "1024 768 0 0 10 0 0", "1024 768 0 0 29 0 0",
        "1024 768 0 0 87 1 0", "1024 768 0 0 87 2 0", "1024 768 0 0 87 0 1", "1024 768 0 0 87 0 2", "1920 1080 0 0 87 0 0",
        "800 600 120 1 87 0 0", "640 480 30 1 87 0 0", "1280 1024 144 1 87 0 0", "1366 768 0 0 87 0 0", "1024 768 0 0 2 0 0",
        "1024 768 0 0 91 0 0", "1024 768 0 0 88 0 0", "1024 768 0 0 85 0 0", "1024 768 0 0 11 0 0", "1024 768 0 0 26 0 0",
        "1024 768 0 0 90 0 0", "1024 768 0 0 27 0 0", "1024 768 0 0 23 0 0", "1024 768 0 0 89 0 0", "1024 768 0 0 0xffff 0 0",
        "1216 792 0 0 87 0 0", "1215 792 0 0 87 0 0", "1217 792 0 0 87 0 0", "1323 784 0 0 87 0 0", "1366 769 0 0 87 0 0",
        "1440 768 0 0 87 0 0", "1024 1080 0 0 87 0 0", "2000 600 0 0 87 0 0", "700 1100 0 0 87 0 0", "1600 1000 0 0 87 0 0",
        "1024 768 0 0 87 3 0", "1024 768 0 0 87 4 0", "1024 768 0 0 87 0 3", "1024 768 0 0 87 0 4", "1024 768 64 0 87 0 0",
        "1024 768 128 2 87 0 0", "1024 768 0xffffffff 1 87 0 0", "640 480 1 1 87 0 0", "0 0 0 0 0 0 0", "1024 768 0 0 29 1 1",
    ];
    for (i, w) in wants.iter().enumerate() {
        writeln!(s, "case closest-{i}\n{dev}\nclosest {w}\nclosest {w} dev\nend");
    }
}
