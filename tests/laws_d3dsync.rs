//! Laws of the d3d11dxgi models (maps, deferred contexts, shared resources, GDI surfaces, forced
//! sample counts, swap chains, display modes) and of the D3D9 additions the same work brought
//! (caps, volumes, video surfaces, point sizes): what the documentation states as properties,
//! each over every input of its domain, apart from Windows' answers.
use kikizake::case::parse_cases;
use kikizake::generators::d3ddraw::{shader, Prog};
use kikizake::generators::dxbc::hex;
use kikizake::model::d3d9draw::{point_covers, point_culled, point_pixel, point_size, volume_levels, PointScale, MAX_EXTENT, MAX_POINT_SIZE};
use kikizake::model::d3dchain::{chain_verdict, closest_verdict, modes_verdict, present1_verdict, present_verdict, resize_verdict, ChainDesc, Effect, Rect, DESKTOP, MODES, SCANOUT, WINDOW};
use kikizake::model::d3dsync::{acquire, map_bytes, map_verdict, rast1_verdict, release, share_verdict, Keyed, MapAsk, MapType, Side, Usage, E_INVALIDARG, INVALID_CALL, MAP_WITHOUT_DISCARD, MISC_GDI, MISC_KEYED, MISC_NTHANDLE, MISC_SHARED, WAIT_TIMEOUT};
use kikizake::model::run_case;

const DO_NOT_WAIT: u32 = 0x10_0000;
const CPU_WRITE: u32 = 0x1_0000;
const CPU_READ: u32 = 0x2_0000;

/// one case's model lines
fn run(body: &str) -> Vec<String> {
    let c = &parse_cases(&format!("case law\n{body}\nend\n"))[0];
    match run_case(c) {
        Ok(out) => out,
        Err(e) => panic!("the model has no answer ({e:?}) for:\n{body}"),
    }
}

/// the rows of the last `read` line's block
fn last_read(out: &[String]) -> Vec<String> {
    let at = out.iter().rposition(|l| l.starts_with("read ")).unwrap_or_else(|| panic!("no read in {out:?}"));
    let rows: usize = out[at].split(' ').nth(1).and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("read line {}", out[at]));
    out[at + 1..at + 1 + rows].to_vec()
}

fn hexbytes(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn fbits(v: f32) -> String {
    format!("{:#x}", v.to_bits())
}

/// D3DSYNC.MAP, MAP.FLAGS, MAP.USAGE, MAP.DEFERRED over every usage, CPU access, kind,
/// subresource, map type 0 .. 6, flag word and context: a map is taken only as D3D11_MAP and
/// D3D11_USAGE allow, DO_NOT_WAIT the only flag and never with DISCARD or NO_OVERWRITE, a
/// deferred context's maps DISCARD first and NO_OVERWRITE after it on dynamic resources
#[test]
fn maps_keep_to_usage_and_access() {
    let usages = [Usage::Default, Usage::Immutable, Usage::Dynamic, Usage::Staging];
    let mut taken = 0;
    for usage in usages {
        for cpu in [0, CPU_WRITE, CPU_READ, CPU_WRITE | CPU_READ] {
            for buffer in [false, true] {
                for sub_inside in [false, true] {
                    for ty in 0..=6u32 {
                        for flags in [0, DO_NOT_WAIT, 1, 0x20_0000, DO_NOT_WAIT | 1] {
                            for deferred in [None, Some(false), Some(true)] {
                                let a = MapAsk { usage, cpu, buffer, sub_inside, ty, flags, deferred };
                                let v = map_verdict(a);
                                let kind = MapType::of(ty);
                                if flags & !DO_NOT_WAIT != 0 || kind.is_none() {
                                    assert_eq!(v, Err(E_INVALIDARG), "{a:?}");
                                    continue;
                                }
                                if flags == DO_NOT_WAIT && matches!(kind, Some(MapType::Discard | MapType::NoOverwrite)) {
                                    assert_eq!(v, Err(E_INVALIDARG), "{a:?}");
                                    continue;
                                }
                                match v {
                                    Ok(t) => {
                                        taken += 1;
                                        assert_eq!(Some(t), kind, "{a:?}");
                                        assert!(sub_inside, "{a:?}: a subresource past the resource mapped");
                                        assert!(matches!(usage, Usage::Dynamic | Usage::Staging), "{a:?}: no CPU access mapped");
                                        if t.reads() {
                                            assert!(usage == Usage::Staging && cpu & CPU_READ != 0, "{a:?}: read without CPU read access");
                                        }
                                        if usage == Usage::Staging && t.writes() {
                                            assert!(cpu & CPU_WRITE != 0, "{a:?}: a staging write without CPU write access");
                                        }
                                        if usage == Usage::Dynamic {
                                            assert!(matches!(t, MapType::Discard | MapType::NoOverwrite), "{a:?}");
                                        }
                                        if let Some(discarded) = deferred {
                                            assert!(usage == Usage::Dynamic, "{a:?}");
                                            assert!(t == MapType::Discard || discarded, "{a:?}: NO_OVERWRITE before a DISCARD on a deferred context");
                                        }
                                    }
                                    Err(hr) => {
                                        assert!(hr == E_INVALIDARG || hr == MAP_WITHOUT_DISCARD, "{a:?}: {hr:08x}");
                                        if hr == MAP_WITHOUT_DISCARD {
                                            assert_eq!((deferred, kind, usage), (Some(false), Some(MapType::NoOverwrite), Usage::Dynamic), "{a:?}");
                                        }
                                        // (what the documentation takes, refused nowhere)
                                        let documented = sub_inside && flags == 0 && match deferred {
                                            None => usage == Usage::Dynamic && kind == Some(MapType::Discard) || usage == Usage::Staging && cpu == CPU_WRITE | CPU_READ && matches!(kind, Some(MapType::Read | MapType::Write | MapType::ReadWrite)),
                                            Some(_) => usage == Usage::Dynamic && kind == Some(MapType::Discard),
                                        };
                                        assert!(!documented, "{a:?}: a documented map refused");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(taken > 0);
}

/// D3DSYNC.MAP.DISCARD, MAP.READ over every 4-byte-aligned range of a 64-byte buffer: a
/// NO_OVERWRITE write after a whole DISCARD lands on its bytes alone, and a staging buffer's
/// read mapping gives back what its write mappings wrote
#[test]
fn mapped_bytes_land_where_written() {
    for at in (0..64usize).step_by(4) {
        for n in (4..=64 - at).step_by(4) {
            let out = run(&format!("device11\nbuf 0 64 2 1 0x10000 0 0\nbuf 1 64 0 1 0 0 0\nmap 0 0 4 0 11 0 64\nmap 0 0 5 0 13 {at} {n}\ncopy 1 0\nread 1 0 64 1 1"));
            let mut want = map_bytes(11, 64);
            want[at..at + n].copy_from_slice(&map_bytes(13, n));
            assert_eq!(last_read(&out), vec![hexbytes(&want)], "dynamic at {at} n {n}");
            let out = run(&format!("device11\nbuf 0 64 3 0 0x30000 0 0\nmap 0 0 2 0 11 0 64\nmap 0 0 3 0 13 {at} {n}\nmap 0 0 1 0 0 0 64"));
            let read = out.iter().rev().find(|l| l.starts_with("map ")).unwrap_or_else(|| panic!("{out:?}"));
            assert_eq!(read, &format!("map {}", hexbytes(&want)), "staging at {at} n {n}");
        }
    }
}

/// D3DSYNC.KEYED over every sequence of up to five acquires and releases from either device with
/// keys 0 .. 2: one device at most holds the mutex; an acquire takes it only when free and
/// released with that key, its holder's second acquire is an error and the other device's
/// times out; a release by the holder frees it with the new key, by anyone else is an error;
/// nothing that fails changes the mutex
#[test]
fn keyed_mutex_has_one_holder() {
    let ops: Vec<(bool, Side, u32)> = [true, false].iter().flat_map(|&a| [Side::A, Side::B].into_iter().flat_map(move |s| (0..3).map(move |k| (a, s, k)))).collect();
    fn walk(m: Keyed, depth: usize, ops: &[(bool, Side, u32)]) {
        if depth == 0 {
            return;
        }
        for &(is_acquire, side, key) in ops {
            let (hr, after) = if is_acquire { acquire(m, side, key) } else { release(m, side, key) };
            if is_acquire {
                match m.holder {
                    None if m.key == key => {
                        assert_eq!((hr, after), (0, Keyed { key, holder: Some(side) }));
                    }
                    None => assert_eq!((hr, after), (WAIT_TIMEOUT, m)),
                    Some(h) if h == side => assert_eq!((hr, after), (INVALID_CALL, m)),
                    Some(_) => assert_eq!((hr, after), (WAIT_TIMEOUT, m)),
                }
            } else if m.holder == Some(side) {
                assert_eq!((hr, after), (0, Keyed { key, holder: None }));
            } else {
                assert_eq!((hr, after), (INVALID_CALL, m));
            }
            walk(after, depth - 1, ops);
        }
    }
    walk(Keyed::default(), 5, &ops);
}

const RED: &str = "0x3f800000 0 0 0x3f800000";
const GREEN: &str = "0 0x3f800000 0 0x3f800000";
const BLUE: &str = "0 0 0x3f800000 0x3f800000";

/// D3DSYNC.KEYED.DROP over each holder (none, either device) and each device clearing: a clear
/// through a keyed texture lands only when its device holds the mutex
#[test]
fn keyed_lines_land_only_for_the_holder() {
    let head = "device11\ndevice11b\ntex 0 2 4 4 1 1 28 0 0x28 0 0x100 1 0\nshare 0 kmt\nopen 1 0 kmt b\nrtv 0 0 nodesc\nrtv 1 1 nodesc";
    let red_rows = run(&format!("device11\ntex 0 2 4 4 1 1 28 0 0x28 0 0 1 0\nrtv 0 0 nodesc\nclear 0 {RED}\nread 0 0 16 4 1"));
    let zero_rows = vec!["0".repeat(32); 4];
    for holder in [None, Some(0u32), Some(1)] {
        for writer in [0u32, 1] {
            let mut s = format!("{head}\n");
            if let Some(h) = holder {
                s += &format!("km {h} acquire 0 0\n");
            }
            s += &format!("clear {writer} {RED}\n");
            if let Some(h) = holder {
                s += &format!("km {h} release 0\n");
            }
            s += "km 0 acquire 0 0\nread 0 0 16 4 1";
            let rows = last_read(&run(&s));
            let want = if holder == Some(writer) { last_read(&red_rows) } else { zero_rows.clone() };
            assert_eq!(rows, want, "holder {holder:?} writer {writer}");
        }
    }
}

/// the 64 bytes an immediate UpdateSubresource of the whole buffer with `seed` writes
fn whole_update(seed: u32) -> String {
    last_read(&run(&format!("device11\nbuf 1 64 0 1 0 0 0\nupdate 1 0 {seed} 0 0\nread 1 0 64 1 1")))[0].clone()
}

/// D3DSYNC.DEFERRED, DEFERRED.EXEC over every placement of a command list's update among up
/// to two immediate updates before its execution and one after, executed once or twice: the
/// buffer holds the last update in execution order (a list's work lands when it is executed,
/// not when it is recorded)
#[test]
fn deferred_work_lands_at_execute() {
    let (list_seed, imm) = (5u32, [6u32, 7, 8]);
    for before_begin in [false, true] {
        for before in 0..=2usize {
            for after in 0..=1usize {
                for execs in 1..=2usize {
                    let mut s = String::from("device11\nbuf 1 64 0 1 0 0 0\n");
                    let mut last = None;
                    if before_begin {
                        s += &format!("update 1 0 {} 0 0\n", imm[2]);
                        last = Some(imm[2]);
                    }
                    s += &format!("deferred begin\nupdate 1 0 {list_seed} 0 0\ndeferred finish 0 0\n");
                    for &seed in &imm[..before] {
                        s += &format!("update 1 0 {seed} 0 0\n");
                        last = Some(seed);
                    }
                    for _ in 0..execs {
                        s += "deferred exec 0 0\n";
                        last = Some(list_seed);
                    }
                    for &seed in &imm[..after] {
                        s += &format!("update 1 0 {seed} 0 0\n");
                        last = Some(seed);
                    }
                    s += "read 1 0 64 1 1";
                    let want = last.map_or_else(|| "0".repeat(128), whole_update);
                    assert_eq!(last_read(&run(&s)), vec![want], "{s}");
                }
            }
        }
    }
}

/// D3DSYNC.DEFERRED.NONE over every list index: executing a list never finished, or finishing
/// with nothing recorded, does nothing to the buffers
#[test]
fn lists_never_made_do_nothing() {
    for l in 0..4 {
        let out = run(&format!("device11\nbuf 1 64 0 1 0 0 0\nupdate 1 0 9 0 0\ndeferred exec {l} 0\ndeferred finish {l} 0\nread 1 0 64 1 1"));
        assert!(out.contains(&"deferred nolist".to_string()) && out.contains(&"deferred none".to_string()), "{out:?}");
        assert_eq!(last_read(&out), vec![whole_update(9)], "list {l}");
    }
}

/// D3DSYNC.DEFERRED.READ over each buffer usage and a texture: a deferred context cannot read
/// back (Map fails), nor does that read stop the immediate context's
#[test]
fn deferred_contexts_read_nothing() {
    for res in ["buf 0 64 0 1 0 0 0", "buf 0 64 2 1 0x10000 0 0", "buf 0 64 3 0 0x30000 0 0", "tex 0 2 4 4 1 1 28 0 0x28 0 0 1 0"] {
        let out = run(&format!("device11\n{res}\ndeferred begin\nread 0 0 16 1 1\ndeferred finish 0 0\nread 0 0 16 1 1"));
        let fails = out.iter().filter(|l| *l == "read map hr 80070057").count();
        assert_eq!(fails, 1, "{res}: {out:?}");
        assert!(out.last().is_some_and(|l| l.chars().all(|c| c == '0') && l.len() == 32), "{res}: {out:?}");
    }
}

/// D3DSYNC.DEFERRED.UPDATE over every 4-byte-aligned box of a 64-byte buffer: a command list's
/// boxed update takes its bytes from the data moved by the box's left edge (the whole update's
/// bytes inside the box), an immediate one from the data's start
#[test]
fn deferred_box_updates_move_the_source() {
    let whole = whole_update(6);
    for l in (0..64usize).step_by(4) {
        for r in (l + 4..=64).step_by(4) {
            let out = run(&format!("device11\nbuf 1 64 0 1 0 0 0\ndeferred begin\nupdate 1 0 6 0 0 {l} 0 0 {r} 1 1\ndeferred finish 0 0\ndeferred exec 0 0\nread 1 0 64 1 1"));
            let mut want = "0".repeat(128);
            want.replace_range(2 * l..2 * r, &whole[2 * l..2 * r]);
            assert_eq!(last_read(&out), vec![want], "deferred box {l} .. {r}");
            let out = run(&format!("device11\nbuf 1 64 0 1 0 0 0\nupdate 1 0 6 0 0 {l} 0 0 {r} 1 1\nread 1 0 64 1 1"));
            let mut want = "0".repeat(128);
            want.replace_range(2 * l..2 * r, &whole[..2 * (r - l)]);
            assert_eq!(last_read(&out), vec![want], "immediate box {l} .. {r}");
        }
    }
}

/// D3DSYNC.THREADING on both architectures: WARP's device creates from many threads and its
/// command lists are the runtime's
#[test]
fn threading_is_concurrent_creates_and_runtime_lists() {
    for arch in [32, 64] {
        kikizake::model::set_arch(arch);
        assert_eq!(run("device11\ndeferred threading").last().map(String::as_str), Some("threading 1 0"));
    }
    kikizake::model::set_arch(64);
}

/// D3DSYNC.SHARE over every set of the misc bits SHARED, KEYEDMUTEX, GDI_COMPATIBLE,
/// NTHANDLE and TEXTURECUBE, as either handle kind: an NT handle only of an NTHANDLE resource and
/// a KMT one only of the others; a KMT handle exists only for SHARED or KEYEDMUTEX
#[test]
fn share_handles_follow_the_misc_flags() {
    for bits in 0..32u32 {
        let misc = [MISC_SHARED, MISC_KEYED, MISC_GDI, MISC_NTHANDLE, 4].iter().enumerate().filter(|(i, _)| bits >> i & 1 != 0).fold(0, |m, (_, b)| m | b);
        for nt in [false, true] {
            let v = share_verdict(misc, nt);
            if nt != (misc & MISC_NTHANDLE != 0) {
                assert_eq!(v, Err(E_INVALIDARG), "{misc:#x} nt {nt}");
            } else if nt {
                assert_eq!(v, Ok(true), "{misc:#x}");
            } else {
                assert_eq!(v, Ok(misc & (MISC_SHARED | MISC_KEYED) != 0), "{misc:#x}");
            }
        }
    }
}

/// D3DSYNC.SHARE.OPEN over each sharing kind, handle kind and access, opened as either kind on
/// either device: an open succeeds exactly when a handle was made, is opened as its own kind and
/// has some access, and gives the shared texture's description
#[test]
fn opens_give_the_shared_texture() {
    for misc in [0u32, MISC_SHARED, MISC_KEYED, MISC_SHARED | MISC_NTHANDLE, MISC_KEYED | MISC_NTHANDLE] {
        for (make, access) in [("kmt", None), ("nt", Some(0x1000_0000u32)), ("nt", Some(0x8000_0001)), ("nt", Some(0))] {
            for as_nt in [false, true] {
                for side in ["a", "b"] {
                    let share = access.map_or_else(|| "share 0 kmt".to_string(), |a| format!("share 0 nt {a:#x}"));
                    let out = run(&format!("device11\ndevice11b\ntex 0 2 4 4 1 1 28 0 0x28 0 {misc:#x} 1 0\n{share}\nopen 1 0 {} {side}", if as_nt { "nt" } else { "kmt" }));
                    let made = out.contains(&"share ok".to_string());
                    let opened = out.last().is_some_and(|l| l.starts_with("open = "));
                    let want = made && as_nt == (make == "nt") && access != Some(0);
                    assert_eq!(opened, want, "{misc:#x} {share} as nt {as_nt} {side}: {out:?}");
                    if opened {
                        let tex = out.iter().find(|l| l.starts_with("tex = ")).unwrap_or_else(|| panic!("{out:?}"));
                        assert_eq!(out.last().map(|l| &l[7..]), Some(&tex[6..]), "{out:?}");
                    }
                }
            }
        }
    }
}

/// D3DSYNC.SHARE.ORDER over every sequence of up to three clears through either device's view in
/// red, green or blue, with and without a flush between: both views read the last clear
#[test]
fn shared_clears_show_through_both_views() {
    let colors = [RED, GREEN, BLUE];
    let solid: Vec<Vec<String>> = colors.iter().map(|c| last_read(&run(&format!("device11\ntex 0 2 4 4 1 1 28 0 0x28 0 0 1 0\nrtv 0 0 nodesc\nclear 0 {c}\nread 0 0 16 4 1")))).collect();
    let steps: Vec<(u32, usize)> = (0..2).flat_map(|v| (0..3).map(move |c| (v, c))).collect();
    let mut seqs: Vec<Vec<(u32, usize)>> = steps.iter().map(|s| vec![*s]).collect();
    for _ in 0..2 {
        let longer: Vec<Vec<(u32, usize)>> = seqs.iter().filter(|q| q.len() == seqs.last().map_or(0, Vec::len)).flat_map(|q| steps.iter().map(move |s| [q.clone(), vec![*s]].concat())).collect();
        seqs.extend(longer);
    }
    for seq in &seqs {
        for flush in [false, true] {
            let mut s = String::from("device11\ndevice11b\ntex 0 2 4 4 1 1 28 0 0x28 0 0x2 1 0\nshare 0 kmt\nopen 1 0 kmt b\nrtv 0 0 nodesc\nrtv 1 1 nodesc\n");
            for &(v, c) in seq {
                s += &format!("clear {v} {}\n", colors[c]);
                if flush {
                    s += "finish\n";
                }
            }
            s += "finish\nread 0 0 16 4 1\nread 1 0 16 4 1";
            let out = run(&s);
            let at = out.iter().position(|l| l.starts_with("read ")).unwrap_or_else(|| panic!("{out:?}"));
            let want = &solid[seq.last().map_or(0, |x| x.1)];
            assert_eq!(&out[at + 1..at + 5], &want[..], "{seq:?} flush {flush}");
            assert_eq!(&last_read(&out), want, "{seq:?} flush {flush}");
        }
    }
}

/// D3DSYNC.GDI, GDI.FILL over every rectangle of even corners in an 8x8 surface, in two colors:
/// GDI's fill writes the rectangle's pixels as blue, green, red bytes with the alpha byte 0, and
/// leaves the rest as the clear left it
#[test]
fn gdi_fills_write_their_rectangle_alpha_zero() {
    for (rgb, px) in [("#ff8000", "0080ff00"), ("#102030", "30201000")] {
        for l in (0..8).step_by(2) {
            for r in (l + 2..=8).step_by(2) {
                for t in (0..8).step_by(2) {
                    for b in (t + 2..=8).step_by(2) {
                        let out = run(&format!("device11\ntex 0 2 8 8 1 1 87 0 0x28 0 0x200 1 0\nrtv 0 0 nodesc\nclear 0 {BLUE}\ngetdc 0 0\ngdifill {l} {t} {r} {b} {rgb}\nreleasedc 0\nread 0 0 32 8 1"));
                        let rows = last_read(&out);
                        for (y, row) in rows.iter().enumerate() {
                            for x in 0..8 {
                                let inside = (l..r).contains(&x) && (t..b).contains(&y);
                                // (B8G8R8A8 blue cleared: bytes ff 00 00 ff read as blue first)
                                let want = if inside { px } else { "ff0000ff" };
                                assert_eq!(&row[8 * x..8 * x + 8], want, "{rgb} rect {l} {t} {r} {b} at {x} {y}");
                            }
                        }
                    }
                }
            }
        }
    }
}

/// D3DSYNC.GDI.HELD over each clear color and GetDC's discard: a clear while GDI holds the
/// surface's DC is dropped
#[test]
fn a_held_dc_drops_clears() {
    let before = last_read(&run(&format!("device11\ntex 0 2 8 8 1 1 87 0 0x28 0 0x200 1 0\nrtv 0 0 nodesc\nclear 0 {BLUE}\nread 0 0 32 8 1")));
    for c in [RED, GREEN, BLUE, "0 0 0 0"] {
        let out = run(&format!("device11\ntex 0 2 8 8 1 1 87 0 0x28 0 0x200 1 0\nrtv 0 0 nodesc\nclear 0 {BLUE}\ngetdc 0 0\nclear 0 {c}\nreleasedc 0\nread 0 0 32 8 1"));
        assert_eq!(last_read(&out), before, "clear {c}");
    }
}

/// D3DSYNC.RAST1 over every forced count 0 .. 64, multisampling and antialiased lines, fill and
/// cull mode: CreateRasterizerState1 takes the counts of WARP's patterns (0, 1, 4, 8; 1 not with
/// multisampling) and gives back the description with the count last
#[test]
fn forced_counts_are_the_patterns() {
    for fill in [2u32, 3] {
        for cull in 1..=3u32 {
            for ms in 0..=1u32 {
                for aa in 0..=1u32 {
                    for n in 0..=64u32 {
                        let words = [fill, cull, 0, 0, 0, 0, 1, 0, ms, aa, n];
                        let got = rast1_verdict(&words);
                        let ok = matches!(n, 0 | 1 | 4 | 8) && !(n == 1 && ms != 0);
                        assert_eq!(got.is_some(), ok, "{words:?}");
                        if let Some(d) = got {
                            assert_eq!(d.last(), Some(&n));
                            assert_eq!(d.len(), 11);
                        }
                    }
                }
            }
        }
    }
}

/// a 16x16 RGBA8 target drawn with `tris` (pixel coordinates) under forced count `n`: the lit
/// pixels
fn tir_lit(tris: &[[(f32, f32); 3]], n: u32) -> Vec<bool> {
    let mut s = String::from("device11\ntex 0 2 16 16 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nclear 0 0 0 0 0\ntarget 0\n");
    s += &format!("shader 0 vs {}\nshader 1 ps {}\nlayout 0 2 2\n", hex(&shader(Prog::Vs)), hex(&shader(Prog::Ps)));
    s += &format!("viewport 0 0 {} {} 0 {}\nrast 3 1 0 0 0 0 1 0 0 0\nrast1 3 1 0 0 0 0 1 0 0 0 {n}\n", fbits(16.0), fbits(16.0), fbits(1.0));
    for t in tris {
        for p in t {
            s += &format!("vtx {} {} {} {} {} 0 0 {}\n", fbits(p.0 / 16.0 * 2.0 - 1.0), fbits(1.0 - p.1 / 16.0 * 2.0), fbits(0.5), fbits(1.0), fbits(1.0), fbits(1.0));
        }
    }
    s += &format!("draw 4 {} 32\nread 0 0 64 16 1", tris.len() * 3);
    last_read(&run(&s)).iter().flat_map(|r| (0..16).map(move |x| &r[8 * x..8 * x + 8] != "00000000").collect::<Vec<_>>()).collect()
}

/// D3DSYNC.TIR over every triangle of three corners of a set of twelve points (both windings):
/// forced count 1 lights what plain rasterization lights, and every count lights only pixels
/// the triangle's bounding box reaches
#[test]
fn forced_coverage_stays_in_the_triangle() {
    let mut lit_any = 0;
    let pts = [(1.0f32, 1.0f32), (14.5, 2.25), (3.0, 13.75), (8.0, 8.0), (8.3, 8.0), (8.0, 8.3), (2.1, 1.0), (2.4, 15.0), (15.0, 7.6), (0.0, 0.0), (16.0, 1.2), (11.75, 12.5)];
    for i in 0..pts.len() {
        for j in i + 1..pts.len() {
            for k in j + 1..pts.len() {
                for tri in [[pts[i], pts[j], pts[k]], [pts[i], pts[k], pts[j]]] {
                    let plain = tir_lit(&[tri], 0);
                    lit_any += plain.iter().filter(|&&l| l).count();
                    assert_eq!(tir_lit(&[tri], 1), plain, "{tri:?}");
                    let (x0, x1) = (tri.iter().map(|p| p.0).fold(f32::MAX, f32::min), tri.iter().map(|p| p.0).fold(f32::MIN, f32::max));
                    let (y0, y1) = (tri.iter().map(|p| p.1).fold(f32::MAX, f32::min), tri.iter().map(|p| p.1).fold(f32::MIN, f32::max));
                    for n in [4, 8] {
                        for (at, lit) in tir_lit(&[tri], n).iter().enumerate() {
                            let (x, y) = ((at % 16) as f32, (at / 16) as f32);
                            if *lit {
                                assert!(x + 1.0 > x0 && x < x1 && y + 1.0 > y0 && y < y1, "{tri:?} n {n}: pixel {x} {y} outside the bounding box");
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(lit_any > 1000, "{lit_any}");
}

fn desc(w: u32, h: u32, fmt: u32, count: u32, buffers: u32, scaling: u32, effect: u32, alpha: u32, flags: u32) -> ChainDesc {
    ChainDesc { w, h, fmt, stereo: 0, count, q: 0, usage: 0x20, buffers, scaling, effect, alpha, flags }
}

const FLAG_BITS: [u32; 7] = [1, 2, 4, 0x40, 0x200, 0x800, 0x1000];

fn flag_sets() -> Vec<u32> {
    (0..1u32 << FLAG_BITS.len()).map(|b| FLAG_BITS.iter().enumerate().filter(|(i, _)| b >> i & 1 != 0).fold(0, |m, (_, f)| m | f)).collect()
}

/// D3DSYNC.CHAIN, CHAIN.FORMAT over every swap effect 0 .. 5, buffer count 0 .. 17, format, sample
/// count, scaling, alpha mode and set of the measured flags, sized and not: a chain is made only
/// of a swap effect, 1 .. 16 buffers (the flip model 2 .. 16), the flip model single-sampled, and
/// its description is the one asked with a width or height of 0 the window's
#[test]
fn chains_keep_to_their_model() {
    let mut made = 0;
    for effect in 0..=5u32 {
        for buffers in 0..=17u32 {
            for fmt in [87u32, 28, 24, 10, 29, 91, 2, 85, 0] {
                for count in [1u32, 2, 4, 8] {
                    for scaling in 0..=3u32 {
                        for alpha in 0..=4u32 {
                            for flags in flag_sets() {
                                for (w, h) in [(0u32, 0u32), (16, 16), (0, 8)] {
                                    let d = desc(w, h, fmt, count, buffers, scaling, effect, alpha, flags);
                                    let Ok(Ok(got)) = chain_verdict(d) else { continue };
                                    made += 1;
                                    let e = Effect::of(effect).unwrap_or_else(|| panic!("{d:?}: made without a swap effect"));
                                    let least = if e.flip() { 2 } else { 1 };
                                    assert!((least..=16).contains(&buffers), "{d:?}");
                                    assert!(!e.flip() || count == 1, "{d:?}");
                                    assert_eq!(got, ChainDesc { w: if w == 0 { WINDOW } else { w }, h: if h == 0 { WINDOW } else { h }, ..d });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(made > 0);
}

/// D3DSYNC.CHAIN.RESIZE over chains of each model and every count 0 .. 17, size, format and set of
/// the measured flags: a resize keeps what 0 asks to keep, takes the rest, never changes the
/// waitable-object and tearing flags, and keeps the model's buffer counts
#[test]
fn resizes_keep_what_zero_keeps() {
    for (effect, buffers, flags) in [(0u32, 1u32, 0u32), (1, 2, 2), (3, 2, 0), (3, 3, 0x40), (4, 2, 0x800)] {
        let d = desc(16, 16, 87, 1, buffers, 0, effect, 0, flags);
        let e = Effect::of(effect).unwrap_or_else(|| panic!("{effect}"));
        for k in 0..=17u32 {
            for (w, h) in [(0u32, 0u32), (8, 8), (32, 4)] {
                for f in [0u32, 87, 28, 24, 10, 29, 91, 2] {
                    for fl in flag_sets() {
                        let Ok(v) = resize_verdict(&d, k, w, h, f, fl) else { continue };
                        if (fl ^ flags) & (0x40 | 0x800) != 0 {
                            assert_eq!(v, Err(E_INVALIDARG), "{d:?} {k} {f} {fl:#x}");
                            continue;
                        }
                        let Ok(n) = v else { continue };
                        assert_eq!(n.buffers, if k == 0 { buffers } else { k });
                        assert!((if e.flip() { 2 } else { 1 }..=16).contains(&n.buffers), "{n:?}");
                        assert_eq!(n.fmt, if f == 0 { 87 } else { f });
                        assert_eq!((n.w, n.h), (if w == 0 { WINDOW } else { w }, if h == 0 { WINDOW } else { h }));
                        assert_eq!(n.flags, fl);
                        assert_eq!((n.effect, n.count, n.scaling, n.alpha), (d.effect, d.count, d.scaling, d.alpha));
                    }
                }
            }
        }
    }
}

/// a 4x4 B8G8R8A8 chain of the effect and count
fn chain_line(effect: u32, buffers: u32) -> String {
    format!("device11\nsc11 4 4 87 0 1 0 0x20 {buffers} 0 {effect} 0 0")
}

/// D3DSYNC.CHAIN.BUFFER over each model and count: GetBuffer gives each of the chain's buffers
/// (a DISCARD chain's first alone) as a texture of its description, and refuses the others
#[test]
fn getbuffer_gives_the_chain_buffers() {
    for (effect, counts) in [(0u32, 1..=4u32), (1, 1..=4), (3, 2..=4), (4, 2..=4)] {
        let e = Effect::of(effect).unwrap_or_else(|| panic!("{effect}"));
        for n in counts {
            let mut s = chain_line(effect, n);
            for i in 0..=n {
                s += &format!("\nsc11buf {i} {i}");
            }
            let out = run(&s);
            let bufs: Vec<&String> = out.iter().filter(|l| l.starts_with("sc11buf")).collect();
            assert_eq!(bufs.len(), n as usize + 1, "{out:?}");
            let reach = if e.discards() { 1 } else { n };
            for (i, l) in bufs.iter().enumerate() {
                if (i as u32) < reach {
                    assert_eq!(l.as_str(), "sc11buf = 4 4 1 1 57 1 0 0 20 0 0", "{effect} {n} {i}");
                } else {
                    assert_eq!(l.as_str(), format!("sc11buf hr {INVALID_CALL:08x}"), "{effect} {n} {i}");
                }
            }
        }
    }
}

const PRESENT_BITS: [u32; 9] = [1, 2, 4, 8, 0x10, 0x20, 0x40, 0x200, 0x400];

/// D3DSYNC.PRESENT over each model, chain flag, sync interval 0 .. 8 and set of present flags: a
/// present is refused for an interval past 4 and for the stereo, restrict-to-output and duration
/// flags, tearing on a flip chain, and taken with TEST, DO_NOT_SEQUENCE, RESTART and DO_NOT_WAIT
#[test]
fn presents_keep_to_their_flags() {
    for e in [Effect::Discard, Effect::Sequential, Effect::FlipSequential, Effect::FlipDiscard] {
        for chain_flags in [0u32, 0x800] {
            for sync in 0..=8u32 {
                for b in 0..1u32 << PRESENT_BITS.len() {
                    let flags = PRESENT_BITS.iter().enumerate().filter(|(i, _)| b >> i & 1 != 0).fold(0, |m, (_, f)| m | f);
                    let Ok(v) = present_verdict(e, chain_flags, sync, flags) else { continue };
                    let refused = sync > 4 || flags & (0x10 | 0x20 | 0x40 | 0x200) != 0 || flags & 0x400 != 0 && e.flip();
                    assert_eq!(v, if refused { Err(INVALID_CALL) } else { Ok(()) }, "{e:?} {chain_flags:#x} {sync} {flags:#x}");
                }
            }
        }
    }
}

/// D3DSYNC.PRESENT.COUNT over each model and every sequence of up to four presents plain, TEST or
/// DO_NOT_SEQUENCE: the present count counts every present but TEST's
#[test]
fn present_count_counts_presents() {
    for (effect, n) in [(0u32, 1u32), (1, 2), (3, 2), (4, 2)] {
        let mut seqs: Vec<Vec<u32>> = vec![vec![]];
        for _ in 0..4 {
            let next: Vec<Vec<u32>> = seqs.iter().filter(|q| q.len() == seqs.last().map_or(0, Vec::len)).flat_map(|q| [0u32, 1, 2].into_iter().map(move |f| [q.clone(), vec![f]].concat())).collect();
            seqs.extend(next);
        }
        for seq in &seqs {
            let mut s = chain_line(effect, n);
            for f in seq {
                s += &format!("\nsc11present 0 {f}");
            }
            s += "\nsc11count";
            let want = seq.iter().filter(|&&f| f != 1).count();
            assert_eq!(run(&s).last(), Some(&format!("count hr 00000000 {want}")), "{effect} {seq:?}");
        }
    }
}

/// D3DSYNC.PRESENT.INDEX over flip chains of 2 .. 4 buffers and up to five presents: the current
/// back buffer index reads 0 after every present
#[test]
fn flip_index_is_always_zero() {
    for effect in [3u32, 4] {
        for n in 2..=4 {
            let mut s = chain_line(effect, n);
            for _ in 0..5 {
                s += "\nsc11present 0 0";
            }
            let out = run(&s);
            let presents: Vec<&String> = out.iter().filter(|l| l.starts_with("present ")).collect();
            assert_eq!(presents.len(), 5);
            assert!(presents.iter().all(|l| l.as_str() == "present hr 00000000 index 0"), "{out:?}");
        }
    }
}

/// D3DSYNC.PRESENT.ROTATE, PRESENT.KEEP over each model, count and up to four frames, each
/// cleared to its own color: after the k-th present the back buffer holds the frame of k - n + 1
/// (n buffers rotating; before any, the buffers' zeros), a DISCARD chain's and a one-buffer
/// chain's what was cleared last
#[test]
fn buffers_rotate_one_per_present() {
    let colors = [RED, GREEN, BLUE, "0x3f800000 0x3f800000 0 0x3f800000"];
    let solid: Vec<Vec<String>> = colors.iter().map(|c| last_read(&run(&format!("device11\ntex 0 2 4 4 1 1 87 0 0x28 0 0 1 0\nrtv 0 0 nodesc\nclear 0 {c}\nread 0 0 16 4 1")))).collect();
    let zero = vec!["0".repeat(32); 4];
    for (effect, counts) in [(0u32, 1..=1u32), (1, 1..=3), (3, 2..=3), (4, 2..=3)] {
        let e = Effect::of(effect).unwrap_or_else(|| panic!("{effect}"));
        for n in counts {
            for frames in 1..=4usize {
                let mut s = chain_line(effect, n) + "\nsc11buf 0 0\nrtv 0 0 nodesc";
                for c in &colors[..frames] {
                    s += &format!("\nclear 0 {c}\nsc11present 0 0");
                }
                s += "\nread 0 0 16 4 1";
                let k = frames as i64;
                let rotates = !matches!(e, Effect::Discard) && !(e == Effect::Sequential && n == 1);
                let want = if !rotates {
                    solid[frames - 1].clone()
                } else {
                    let f = k - i64::from(n) + 1;
                    if f >= 1 { solid[(f - 1) as usize].clone() } else { zero.clone() }
                };
                assert_eq!(last_read(&run(&s)), want, "effect {effect} n {n} frames {frames}");
            }
        }
    }
}

/// every rectangle inside a 4x4 buffer
fn rects4() -> Vec<Rect> {
    let mut v = Vec::new();
    for l in 0..4 {
        for r in l + 1..=4 {
            for t in 0..4 {
                for b in t + 1..=4 {
                    v.push([l, t, r, b]);
                }
            }
        }
    }
    v
}

/// D3DSYNC.PRESENT1 over each model, first present or later, no dirty rectangle or any one
/// inside a 4x4 buffer, and no scroll or any scroll of an inside rectangle by -2 .. 2: DISCARD
/// models take no dirty rectangle, no chain's first present a partial one, the bit-block
/// transfer model no scroll, the flip model none whose source leaves the buffer; the rest is
/// taken
#[test]
fn present1_parameters_keep_to_the_buffer() {
    let rects = rects4();
    let inside = |r: &Rect| r[0] >= 0 && r[1] >= 0 && r[2] <= 4 && r[3] <= 4;
    for e in [Effect::Discard, Effect::Sequential, Effect::FlipSequential, Effect::FlipDiscard] {
        for presents in [0u32, 1] {
            let dirties: Vec<Vec<Rect>> = std::iter::once(vec![]).chain(rects.iter().map(|r| vec![*r])).collect();
            for dirty in &dirties {
                let scrolls: Vec<Option<(Rect, [i64; 2])>> = std::iter::once(None).chain(rects.iter().flat_map(|r| (-2..=2).flat_map(move |dx| (-2..=2).map(move |dy| Some((*r, [dx, dy])))))).collect();
                for scroll in scrolls {
                    let Ok(v) = present1_verdict(e, presents, (4, 4), dirty, scroll) else { continue };
                    let partial = !dirty.is_empty() || scroll.is_some();
                    let src_out = scroll.is_some_and(|(r, [dx, dy])| !inside(&[r[0] - dx, r[1] - dy, r[2] - dx, r[3] - dy]));
                    let refused = !dirty.is_empty() && e.discards() || partial && presents == 0 || scroll.is_some() && !e.flip() || src_out;
                    assert_eq!(v, if refused { Err(INVALID_CALL) } else { Ok(()) }, "{e:?} {presents} {dirty:?} {scroll:?}");
                }
            }
        }
    }
}

/// the 16 pixels (8 hex digits each) of a 4x4 read
fn pixels(rows: &[String]) -> Vec<String> {
    rows.iter().flat_map(|r| (0..4).map(move |x| r[8 * x..8 * x + 8].to_string())).collect()
}

/// D3DSYNC.PRESENT1.COPY over every dirty rectangle of a 4x4 FLIP_SEQUENTIAL chain of two
/// buffers: the presented frame is the frame before outside the dirty rectangle and what the
/// application wrote inside it
#[test]
fn flip_presents_carry_the_frame_before() {
    for r in rects4() {
        let s = format!("{}\nsc11buf 0 0\nsc11buf 1 1\nrtv 0 0 nodesc\nclear 0 {RED}\nsc11present1 0 0 0 0 0 0 0 0 0 0\nupdate 0 0 21 16 0 {} {} 0 {} {} 1\nread 0 0 16 4 1\nsc11present1 0 0 0 0 0 0 0 0 0 1 {} {} {} {}\nread 1 0 16 4 1", chain_line(3, 2), r[0], r[1], r[2], r[3], r[0], r[1], r[2], r[3]);
        let out = run(&s);
        let at = out.iter().position(|l| l.starts_with("read ")).unwrap_or_else(|| panic!("{out:?}"));
        let written = pixels(&out[at + 1..at + 5]);
        let shown = pixels(&last_read(&out));
        let red = pixels(&last_read(&run(&format!("device11\ntex 0 2 4 4 1 1 87 0 0x28 0 0 1 0\nrtv 0 0 nodesc\nclear 0 {RED}\nread 0 0 16 4 1"))));
        for i in 0..16 {
            let (x, y) = (i as i64 % 4, i as i64 / 4);
            let inside = x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
            assert_eq!(shown[i], if inside { written[i].clone() } else { red[i].clone() }, "rect {r:?} pixel {x} {y}");
        }
    }
}

/// D3DSYNC.PRESENT1.SCROLL over every rectangle of a 4x4 FLIP_SEQUENTIAL chain of two buffers
/// scrolled by every offset -2 .. 2 whose source stays inside, with no dirty rectangle: the
/// presented frame is the frame before, its scrolled rectangle taken from the source
#[test]
fn scrolls_move_the_frame_before() {
    for r in rects4() {
        for dx in -2..=2i64 {
            for dy in -2..=2i64 {
                let src = [r[0] - dx, r[1] - dy, r[2] - dx, r[3] - dy];
                if src[0] < 0 || src[1] < 0 || src[2] > 4 || src[3] > 4 {
                    continue;
                }
                let s = format!("{}\nsc11buf 0 0\nsc11buf 1 1\nupdate 0 0 23 16 0\nread 0 0 16 4 1\nsc11present1 0 0 0 0 0 0 0 0 0 0\nsc11present1 0 0 1 {} {} {} {} {dx} {dy} 0\nread 1 0 16 4 1", chain_line(3, 2), r[0], r[1], r[2], r[3]);
                let out = run(&s);
                let at = out.iter().position(|l| l.starts_with("read ")).unwrap_or_else(|| panic!("{out:?}"));
                let before = pixels(&out[at + 1..at + 5]);
                let shown = pixels(&last_read(&out));
                for i in 0..16 {
                    let (x, y) = (i as i64 % 4, i as i64 / 4);
                    let from = if x >= r[0] && x < r[2] && y >= r[1] && y < r[3] { ((y - dy) * 4 + x - dx) as usize } else { i };
                    assert_eq!(shown[i], before[from], "rect {r:?} by {dx} {dy} pixel {x} {y}");
                }
            }
        }
    }
}

/// D3DSYNC.STATS over each model before any present and the bit-block transfer model after up to
/// three: no frame statistics on the bit-block transfer model, none yet on a flip chain
#[test]
fn frame_statistics_answer_by_model() {
    for (effect, n) in [(0u32, 1u32), (1, 2), (3, 2), (4, 2)] {
        let e = Effect::of(effect).unwrap_or_else(|| panic!("{effect}"));
        let presents = if e.flip() { 0..=0 } else { 0..=3 };
        for k in presents {
            let s = chain_line(effect, n) + &"\nsc11present 0 0".repeat(k) + "\nsc11stats";
            let want = if e.flip() { "stats hr 887a000b" } else { "stats hr 887a0004" };
            assert_eq!(run(&s).last().map(String::as_str), Some(want), "{effect} {k}");
        }
    }
}

/// D3DSYNC.SCREEN over each model and every sequence of up to three full-screen switches: the
/// output is found, each switch is taken and GetFullscreenState gives the last one asked
#[test]
fn full_screen_switches_are_taken() {
    for (effect, n) in [(0u32, 1u32), (1, 2), (3, 2), (4, 2)] {
        for len in 1..=3u32 {
            for bits in 0..1u32 << len {
                let mut s = chain_line(effect, n) + "\nsc11output";
                for i in 0..len {
                    s += &format!("\nsc11full {}", bits >> i & 1);
                }
                let out = run(&s);
                assert!(out.contains(&"output hr 00000000".to_string()), "{out:?}");
                let fulls: Vec<&String> = out.iter().filter(|l| l.starts_with("full ")).collect();
                for (i, l) in fulls.iter().enumerate() {
                    assert_eq!(l.as_str(), format!("full hr 00000000 get 00000000 {}", bits >> i & 1), "{out:?}");
                }
            }
        }
    }
}

/// D3DSYNC.MODES over every format 0 .. 132 and flag word 0 .. 7: the scan-out formats list the
/// same modes, ordered by width then height without repeats, the others none; STEREO is refused
#[test]
fn mode_lists_are_the_scanout_formats() {
    let mut sorted = MODES.to_vec();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted, MODES.to_vec());
    for fmt in 0..=132u32 {
        for flags in 0..=7u32 {
            let Ok(v) = modes_verdict(fmt, flags) else { continue };
            if flags & 4 != 0 {
                assert_eq!(v, Err(INVALID_CALL), "{fmt} {flags}");
            } else {
                assert_eq!(v, Ok(if SCANOUT.contains(&fmt) { MODES.to_vec() } else { vec![] }), "{fmt} {flags}");
            }
        }
    }
}

/// D3DSYNC.MODES.CLOSEST over a grid of sizes, refresh rates, formats and the device given or
/// not: the mode found is a listed one of the nearest area (the first of a tie), no size the
/// desktop's, in the asked format (B8G8R8A8 for 0 with the device)
#[test]
fn closest_mode_is_the_nearest() {
    let sizes: Vec<(u32, u32)> = [0u32, 1, 600, 640, 700, 800, 1000, 1024, 1100, 1280, 1366, 1500, 1600, 1920, 2560, 100_000].iter().flat_map(|&w| [0u32, 1, 480, 600, 700, 768, 900, 1080, 1200, 100_000].into_iter().map(move |h| (w, h))).collect();
    for &(w, h) in &sizes {
        for (num, den) in [(0u32, 0u32), (60, 1), (0, 1), (5, 0)] {
            for fmt in [0u32, 87, 28, 29, 91, 24, 10, 89, 88, 2] {
                for dev in [false, true] {
                    let Ok(v) = closest_verdict([w, h, num, den, fmt, 0, 0], dev) else { continue };
                    let Ok((mw, mh, mf)) = v else { continue };
                    assert!((w == 0) == (h == 0) && !(den == 0 && num != 0), "{w} {h} {num}/{den}");
                    assert!(MODES.contains(&(mw, mh)));
                    let (aw, ah) = if w == 0 { DESKTOP } else { (w, h) };
                    let area = u64::from(aw) * u64::from(ah);
                    let d = |m: &(u32, u32)| (u64::from(m.0) * u64::from(m.1)).abs_diff(area);
                    let best = MODES.iter().map(d).min().unwrap_or(u64::MAX);
                    assert_eq!(d(&(mw, mh)), best, "{w} {h}");
                    assert_eq!(MODES.iter().position(|m| d(m) == best), MODES.iter().position(|m| *m == (mw, mh)), "{w} {h}: not the first of a tie");
                    assert_eq!(mf, if fmt == 0 { 87 } else { fmt });
                    assert!(SCANOUT.contains(&mf));
                }
            }
        }
    }
}

/// D3D9.VOLUME over each extent on each axis around the limit, levels 0 .. 16, usage, format and
/// pool: a volume is made only of extents 1 .. MaxVolumeExtent, with at most the full chain's
/// levels (0: the full chain, one per halving of the largest extent)
#[test]
fn volumes_keep_to_the_extent() {
    let extents = [1u32, 2, 3, 4, 7, 8, 255, 256, 257, 4096, 8192, 8193, 16383, 16384, 16385, 32768, 0];
    for axis in 0..3 {
        for &e in &extents {
            let [w, h, d] = std::array::from_fn(|i| if i == axis { e } else { 4 });
            for levels in 0..=16u32 {
                for usage in [0u32, 0x200, 1, 2] {
                    for f in [21u32, 22, 0x3154_5844] {
                        for pool in 0..=4u32 {
                            let Ok(l) = volume_levels(w, h, d, levels, usage, f, pool) else { continue };
                            assert!([w, h, d].iter().all(|&x| (1..=MAX_EXTENT).contains(&x)), "{w} {h} {d}");
                            let full = w.max(h).max(d).bit_width();
                            assert_eq!(l, if levels == 0 { full } else { levels }, "{w} {h} {d} {levels}");
                            assert!(l <= full);
                            assert!(pool <= 3 && usage & !0x200 == 0, "{usage:#x} {pool}");
                        }
                    }
                }
            }
        }
    }
}

const D9_TARGET: &str = "device swvp\nd9target 16 16 22\nd9clear 1 0xff00ff 0 0";

/// D3D9.YUV.SURFACE, YUV.STRETCH over each video FOURCC the suites ask and three sizes: YUY2 and
/// AYUV surfaces are made and no StretchRect from them lands, the others are not made; the target
/// keeps its clear either way
#[test]
fn video_surfaces_never_stretch() {
    let cleared = run(&format!("{D9_TARGET}\nd9rt"));
    for (code, made) in [(*b"YUY2", true), (*b"AYUV", true), (*b"UYVY", false), (*b"NV12", false), (*b"YV12", false), (*b"I420", false), (*b"GRGB", false), (*b"RGBG", false)] {
        let f = u32::from_le_bytes(code);
        for size in [4u32, 8, 16] {
            let out = run(&format!("{D9_TARGET}\nd9yuv {f:#x} {size} {size} 15 0\nd9rt"));
            let want = if made { "yuv stretch hr 8876086c" } else { "yuv hr 8876086c" };
            assert!(out.contains(&want.to_string()), "{code:?} {size}: {out:?}");
            assert_eq!(out.iter().filter(|l| !l.starts_with("yuv")).collect::<Vec<_>>(), cleared.iter().collect::<Vec<_>>(), "{code:?} {size}");
        }
    }
}

/// D3D9.CAPS on both architectures and both device kinds: the texture and volume extents are
/// MaxVolumeExtent, the point size 8192, one adapter in its group
#[test]
fn caps_hold_the_limits() {
    for arch in [32, 64] {
        kikizake::model::set_arch(arch);
        for dev in ["device", "device swvp"] {
            let out = run(&format!("{dev}\nd9caps"));
            let caps = out.iter().find(|l| l.starts_with("caps ")).unwrap_or_else(|| panic!("{out:?}"));
            let w: Vec<u32> = caps.split(' ').skip(1).map(|x| u32::from_str_radix(x, 16).unwrap_or_else(|_| panic!("{caps}"))).collect();
            assert_eq!(&w[..3], &[MAX_EXTENT; 3]);
            assert_eq!(f32::from_bits(w[3]), MAX_POINT_SIZE);
            assert_eq!(w[6], 1, "{caps}");
        }
    }
    kikizake::model::set_arch(64);
}

/// D3D9.DRAW.POINTSIZE over positions -4 .. 20 in eighths and sizes 0 .. 40 in quarters: a point
/// lights exactly the centers k of c - size / 2 <= k < c + size / 2, size 1 the nearest center;
/// the size is clamped into POINTSIZE_MIN .. POINTSIZE_MAX, scaled by the viewport's height under
/// the identity attenuation
#[test]
fn points_light_their_square() {
    for ci in -32..=160i32 {
        let c = ci as f32 / 8.0;
        for si in 0..=160u32 {
            let s = si as f32 / 4.0;
            for k in -12..=48i16 {
                let lit = (c - s / 2.0) <= f32::from(k) && f32::from(k) < c + s / 2.0;
                assert_eq!(point_covers(c, s, k), lit, "c {c} size {s} k {k}");
            }
            // (a square of size s covers floor(s) or ceil(s) centers)
            let n = (-40..=80i16).filter(|&k| point_covers(c, s, k)).count() as f32;
            assert!(n == s.floor() || n == s.ceil(), "c {c} size {s}: {n}");
        }
        // (size 1: the nearest center alone, halves down)
        let one: Vec<i16> = (-12..=48i16).filter(|&k| point_covers(c, 1.0, k)).collect();
        assert_eq!(one.iter().map(|&k| i64::from(k)).collect::<Vec<_>>(), vec![point_pixel(c, c).0], "c {c}");
    }
    for si in -8..=400i32 {
        let s = si as f32 / 4.0;
        for (min, max) in [(1.0f32, 64.0f32), (4.0, 64.0), (1.0, 3.0), (0.0, 8192.0)] {
            let p = point_size(s, None, min, max);
            assert_eq!(p.raw, s);
            assert!(p.drawn >= min && p.drawn <= max, "{s} {min} {max}");
            if (min..=max).contains(&s) {
                assert_eq!(p.drawn, s);
            }
        }
        for height in [1.0f32, 16.0, 480.0] {
            let p = point_size(s, Some(PointScale { height, a: 1.0, b: 0.0, c: 0.0, d: 3.0 }), 0.0, 1.0e9);
            assert_eq!(p.raw, height * s, "{s} {height}");
        }
    }
}

/// D3D9.DRAW.POINTCULL over positions -4 .. 20 in eighths, sizes -8 .. 40 in quarters and
/// extents 1 .. 17: a point is culled exactly when its size, as a half-width about it, leaves the
/// target's edges 0 .. n; a culled point of a positive size has no pixel center of the extent in
/// its square
#[test]
fn culled_points_leave_the_target() {
    for n in 1..=17i16 {
        for ci in -32..=160i32 {
            let c = ci as f32 / 8.0;
            for si in -32..=160i32 {
                let s = si as f32 / 4.0;
                let culled = point_culled(c, s, n);
                assert_eq!(culled, c + s < 0.0 || c - s >= f32::from(n), "c {c} size {s} n {n}");
                if culled && s > 0.0 {
                    assert!(!(0..n).any(|k| point_covers(c, s, k)), "c {c} size {s} n {n}");
                }
            }
        }
    }
}

/// D3DRES.DESC.SHARED over every set of SHARED, KEYEDMUTEX, GDI_COMPATIBLE and NTHANDLE on each
/// texture description and a buffer: never SHARED with KEYEDMUTEX; NTHANDLE only with SHARED or
/// KEYEDMUTEX on a default-usage single-sampled resource bound as no depth stencil; GDI_COMPATIBLE
/// only on a single-level, single-slice, non-staging render target; a plain shareable render
/// target is made
#[test]
fn shared_descriptions_keep_to_the_rules() {
    let texes = [
        ("2 4 4 1 1 28 0 0x28 0", 1u32, 1u32, 0u32, 0x28u32, 1u32),
        ("2 4 4 1 1 87 0 0x28 0", 1, 1, 0, 0x28, 1),
        ("2 4 4 1 3 28 0 0x28 0", 3, 1, 0, 0x28, 1),
        ("2 4 4 2 1 28 0 0x28 0", 1, 2, 0, 0x28, 1),
        ("2 4 4 1 1 45 0 0x40 0", 1, 1, 0, 0x40, 1),
        ("2 4 4 1 1 28 0 8 0", 1, 1, 0, 8, 1),
        ("2 4 4 1 1 28 2 8 0x10000", 1, 1, 2, 8, 1),
        ("2 4 4 1 1 28 3 0 0x30000", 1, 1, 3, 0, 1),
    ];
    for bits in 0..16u32 {
        let misc = [MISC_SHARED, MISC_KEYED, MISC_GDI, MISC_NTHANDLE].iter().enumerate().filter(|(i, _)| bits >> i & 1 != 0).fold(0, |m, (_, b)| m | b);
        for &(d, mips, array, usage, bind, count) in &texes {
            let out = run(&format!("device11\ntex 0 {d} {misc:#x} {count} 0"));
            let made = out.last().is_some_and(|l| l.starts_with("tex = "));
            if made {
                assert!(misc & (MISC_SHARED | MISC_KEYED) != MISC_SHARED | MISC_KEYED, "{d} {misc:#x}");
                if misc & MISC_NTHANDLE != 0 {
                    assert!(misc & (MISC_SHARED | MISC_KEYED) != 0 && usage == 0 && count == 1 && bind & 0x40 == 0, "{d} {misc:#x}");
                }
                if misc & MISC_GDI != 0 {
                    assert!(bind & 0x20 != 0 && mips == 1 && array == 1 && usage != 3, "{d} {misc:#x}");
                }
            } else {
                assert_ne!(out.last().map(String::as_str), Some("tex hr 00000000"), "{out:?}");
            }
            if (misc == MISC_SHARED || misc == MISC_KEYED || misc == MISC_SHARED | MISC_NTHANDLE) && d == texes[0].0 {
                assert!(made, "{d} {misc:#x}: a documented shareable texture refused");
            }
        }
        let out = run(&format!("device11\nbuf 0 64 0 0x28 0 {misc:#x} 0"));
        if out.last().is_some_and(|l| l.starts_with("buf = ")) {
            assert!(misc & (MISC_SHARED | MISC_KEYED) != MISC_SHARED | MISC_KEYED, "buffer {misc:#x}");
        }
    }
}
