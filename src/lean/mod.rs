//! The Lean proofs (spec/lean/) against the models. Each theorem there is about a Lean
//! definition written as the model's function computes (its mirror); `kikizake lean <mirror>`
//! runs the Lean definitions (spec/lean's `mirror` executable) and the Rust functions on the
//! same arguments, reports each completed comparison, and fails if any answers differ. So a proof holds
//! of the code the goldens test: over the whole stated domain when the mirror is `Every`, on the stated
//! samples when it is `Sampled` (spec/lean/README.md lists which).

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, BufWriter, Write};
mod batch;
mod record;
use std::process::{Command, Stdio};

mod d3d11;
mod d3d12;
mod d3d7;
mod d3d9;
mod d3d9tex;
mod d3dx9;
mod f32;
mod dwrite;
mod dxgi;
mod opengl;
mod gdi;
mod gdiglyph;
mod gdiplus;
pub mod ledger;

/// what a mirror's arguments cover
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    /// every argument of the domain named (the equality is then proved there by enumeration)
    Every(&'static str),
    /// the edges and a fixed pseudo-random sample of the domain named
    Sampled(&'static str),
}

/// one Lean definition and the model function it mirrors
pub struct Mirror {
    /// its name in spec/lean (`Mirror.name`)
    pub name: &'static str,
    /// the Lean file that defines it, from the repository's root
    pub lean: &'static str,
    pub domain: Domain,
    /// calls `each` with every argument list, the same ones in the same order each time
    pub inputs: fn(&mut dyn FnMut(&[i64])),
    /// the model's answer (None: arguments the model's function cannot take)
    pub model: fn(&[i64]) -> Option<Vec<i64>>,
}

/// every mirror, per API
pub fn mirrors() -> Vec<&'static Mirror> {
    // (one API a line)
    let all: &[&[Mirror]] = &[
        opengl::MIRRORS,
        gdi::MIRRORS,
        gdiglyph::MIRRORS,
        gdiplus::MIRRORS,
        d3d12::MIRRORS,
        dxgi::MIRRORS,
        d3d7::MIRRORS,
        d3d9::MIRRORS,
        d3d9tex::MIRRORS,
        d3d11::MIRRORS,
        d3d11::DESC_MIRRORS,
        d3d11::VIEW_MIRRORS,
        d3d11::FILTER_MIRRORS,
        d3d11::MERGE_MIRRORS,
        d3d11::INTERP_MIRRORS,
        d3d11::CLIP_MIRRORS,
        d3d11::LINE_MIRRORS,
        d3d11::LAYOUT_MIRRORS,
        d3d11::LOD_MIRRORS,
        d3d11::COPY_MIRRORS,
        d3d11::RESOLVE_MEAN_MIRRORS,
        dwrite::MIRRORS,
        d3dx9::MIRRORS,
        f32::MIRRORS,
    ];
    all.iter().flat_map(|m| m.iter()).collect()
}

/// the argument as the type the model takes
pub fn arg<T: TryFrom<i64>>(a: &[i64], i: usize) -> Option<T> {
    a.get(i).and_then(|v| T::try_from(*v).ok())
}

/// the binary64 of arguments i and i + 1, its two 32-bit halves
pub fn arg_f64(a: &[i64], i: usize) -> Option<f64> {
    let (hi, lo) = (arg::<u32>(a, i)?, arg::<u32>(a, i.checked_add(1)?)?);
    Some(f64::from_bits(u64::from(hi) << 32 | u64::from(lo)))
}

/// a binary64's two 32-bit halves, a NaN as the one quiet NaN
pub fn f64_halves(x: f64) -> Vec<i64> {
    let b = if x.is_nan() { 0x7ff8_0000_0000_0000 } else { x.to_bits() };
    vec![i64::from(u32::try_from(b >> 32).unwrap_or(0)), i64::from(u32::try_from(b & 0xffff_ffff).unwrap_or(0))]
}

/// a model's single answer
pub fn one(v: impl Into<i64>) -> Option<Vec<i64>> {
    Some(vec![v.into()])
}

/// every value of lo..=hi of each argument (the last one fastest)
pub fn every(ranges: &[(i64, i64)], each: &mut dyn FnMut(&[i64])) {
    if ranges.iter().any(|r| r.0 > r.1) {
        return;
    }
    let mut v: Vec<i64> = ranges.iter().map(|r| r.0).collect();
    loop {
        each(&v);
        let mut done = true;
        for (x, r) in v.iter_mut().zip(ranges).rev() {
            if *x < r.1 {
                *x = x.saturating_add(1);
                done = false;
                break;
            }
            *x = r.0;
        }
        if done {
            return;
        }
    }
}

/// every combination of the ranges' ends, then `n` pseudo-random argument lists in them
pub fn sampled(ranges: &[(i64, i64)], n: usize, seed: u32, each: &mut dyn FnMut(&[i64])) {
    let ends: Vec<(i64, i64)> = ranges.iter().map(|_| (0, 1)).collect();
    every(&ends, &mut |e| {
        let v: Vec<i64> = e.iter().zip(ranges).map(|(&k, r)| if k == 0 { r.0 } else { r.1 }).collect();
        each(&v);
    });
    let mut rng = crate::rng::Sample64::new(seed);
    let mut v: Vec<i64> = ranges.iter().map(|r| r.0).collect();
    for _ in 0..n {
        for (x, r) in v.iter_mut().zip(ranges) {
            *x = rng.range(r.0, r.1);
        }
        each(&v);
    }
}

/// why an argument's samples do not cover their range (None: they do): spanning more than 2^33,
/// fewer than one in 1000 lie past its lowest 2^32 values; spanning past 2^32 below 0 and above,
/// fewer than one in 100 on either side (tests/verification.rs
/// sampled_mirrors_reach_their_whole_ranges)
pub fn uncovered(v: &[i64]) -> Option<String> {
    let (lo, hi) = (*v.iter().min()?, *v.iter().max()?);
    let n = v.len();
    const WIDE: i128 = 1 << 32;
    const BELOW: i128 = -WIDE;
    let wide = WIDE;
    let from_lo = |x: i64| i128::from(x).checked_sub(i128::from(lo)).unwrap_or(0);
    if from_lo(hi) > 1i128 << 33 {
        let past = v.iter().filter(|&&x| from_lo(x) >= wide).count();
        if past.saturating_mul(1000) < n {
            return Some(format!("{past} of {n} samples past {lo} + 2^32 in {lo}..={hi}"));
        }
    }
    if i128::from(lo) < BELOW && i128::from(hi) > wide {
        let below = v.iter().filter(|&&x| x < 0).count();
        let above = n.saturating_sub(below);
        if below.min(above).saturating_mul(100) < n {
            return Some(format!("{below} of {n} samples below 0, {above} not, in {lo}..={hi}"));
        }
    }
    None
}

/// per mirror: (name, calls, first differences)
pub struct Report {
    pub name: &'static str,
    pub calls: usize,
    pub differ: Vec<String>,
}

fn line(name: &str, args: &[i64]) -> String {
    let mut s = String::from(name);
    for a in args {
        s.push(' ');
        s += &a.to_string();
    }
    s
}

fn write_request(w: &mut impl Write, name: &str, args: &[i64]) -> std::io::Result<()> {
    w.write_all(name.as_bytes())?;
    for a in args {
        write!(w, " {a}")?;
    }
    w.write_all(b"\n")
}

fn answer_into(m: &Mirror, args: &[i64], s: &mut String) -> std::fmt::Result {
    s.clear();
    match (m.model)(args) {
        Some(v) => {
            for (i, value) in v.iter().enumerate() {
                if i != 0 {
                    s.push(' ');
                }
                write!(s, "{value}")?;
            }
        }
        None => s.push_str("outside"),
    }
    Ok(())
}

// Match BufRead::lines exactly, but reuse the allocation across answers.
fn read_answer(reader: &mut impl BufRead, s: &mut String) -> std::io::Result<bool> {
    s.clear();
    if reader.read_line(s)? == 0 {
        return Ok(false);
    }
    if s.ends_with('\n') {
        s.truncate(s.len().saturating_sub(1));
        if s.ends_with('\r') {
            s.truncate(s.len().saturating_sub(1));
        }
    }
    Ok(true)
}

fn selected_mirrors(only: Option<&str>, shard: (usize, usize)) -> Vec<&'static Mirror> {
    mirrors().into_iter()
        .filter(|m| only.is_none_or(|prefix| m.name.starts_with(prefix)))
        .enumerate()
        .filter_map(|(index, mirror)| (index.checked_rem(shard.1) == Some(shard.0)).then_some(mirror))
        .collect()
}


// Timing weights are hints for scheduling only. This is the 48 slowest
// mirrors in successful hosted run 51216528228, rounded to seconds; the
// remaining mirrors averaged 5.85 s. New mirrors always get a nonzero
// default and are never excluded. Every worker still runs the same checks.
const WEIGHTS: &[(&str, u64)] = &[
    ("gp.chain", 422),
    ("d3d11.cliptri", 372),
    ("d3d9.line", 361),
    ("d3d9.clip", 325),
    ("gp.render", 245),
    ("d3d9.clipxyz", 235),
    ("d3d9.normal", 230),
    ("gp.flatten", 210),
    ("d3d9.clipdepth", 167),
    ("d3d9.xyz", 164),
    ("d3d9.blendf", 163),
    ("d3d11.clippedaway", 148),
    ("gp.linear_span", 132),
    ("gdi.mix", 122),
    ("x9.bc1", 121),
    ("gp.outline", 110),
    ("gp.recolor", 109),
    ("gdi.arc", 105),
    ("d3d9.rhw", 104),
    ("gp.bezier64", 94),
    ("gp.linear", 93),
    ("gp.wide-coverage", 87),
    ("d3d9.linecut", 83),
    ("d3d9.quadduv", 77),
    ("gp.fill", 73),
    ("d3d9.plane", 72),
    ("d3d11.clipxy", 67),
    ("d3d9.bump", 67),
    ("d3d9.ttf", 65),
    ("d3d12.small_tiles", 65),
    ("d3d11.linecovers", 62),
    ("gdi.glyph", 59),
    ("d3d12.alloc_size", 58),
    ("d3d9.grad", 51),
    ("d3d9.arg", 50),
    ("d3d9.footprint", 49),
    ("d3d9.camera", 47),
    ("d3d11.plane", 47),
    ("gp.too_small", 47),
    ("d3d11.clipline", 43),
    ("d3d9.taps", 42),
    ("gp.arc", 40),
    ("gp.wide-anchors-dashed", 36),
    ("d3d11.quadcorners", 35),
    ("d3d9.stage", 34),
    ("gp.axes", 30),
    ("gp.apply", 30),
    ("gp.wide-centered", 28),
];

fn weight(name: &str) -> u64 {
    WEIGHTS.iter().find_map(|&(n, w)| (n == name).then_some(w)).unwrap_or(6)
}

fn balanced_shards(mut ms: Vec<&'static Mirror>, count: usize) -> Vec<Vec<&'static Mirror>> {
    ms.sort_unstable_by_key(|m| (std::cmp::Reverse(weight(m.name)), m.name));
    let count = count.min(ms.len());
    let mut shards = vec![Vec::new(); count];
    let mut loads = vec![0u64; count];
    for m in ms {
        if let Some((i, load)) = loads.iter_mut().enumerate().min_by_key(|(i, v)| (**v, *i)) {
            if let Some(shard) = shards.get_mut(i) {
                shard.push(m);
                *load = load.saturating_add(weight(m.name));
            }
        }
    }
    shards
}

/// runs every mirror (or those whose name starts with `only`) through the Lean executable
pub fn check(exe: &str, only: Option<&str>) -> Result<Vec<Report>, String> {
    let mut reports = Vec::new();
    compare(exe, selected_mirrors(only, (0, 1)), |report| reports.push(report))?;
    Ok(reports)
}

fn compare(exe: &str, ms: Vec<&'static Mirror>, report: impl FnMut(Report)) -> Result<(), String> {
    compare_wire(exe, ms, false, report)
}

fn compare_wire(exe: &str, ms: Vec<&'static Mirror>, binary: bool, mut report: impl FnMut(Report)) -> Result<(), String> {
    if ms.is_empty() {
        return Err("no mirror by that name".into());
    }
    let mut command = Command::new(exe);
    if binary { command.arg("--binary"); }
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| format!("{exe}: {e}"))?;
    let stdin = child.stdin.take().ok_or("no stdin")?;
    let stdout = child.stdout.take().ok_or("no stdout")?;
    let feed = ms.clone();
    let writer = std::thread::spawn(move || -> std::io::Result<()> {
        let mut w = BufWriter::with_capacity(1 << 20, stdin);
        if binary {
            let mut bw = batch::Writer::new(w);
            for m in feed {
                let mut err = Ok(());
                (m.inputs)(&mut |a| {
                    if err.is_ok() { err = bw.push(m.name, a); }
                });
                err?;
            }
            return bw.finish();
        }
        for m in feed {
            let mut err = Ok(());
            (m.inputs)(&mut |a| {
                if err.is_ok() {
                    err = write_request(&mut w, m.name, a);
                }
            });
            err?;
        }
        w.flush()
    });
    let mut reader = BufReader::with_capacity(1 << 20, stdout);
    let mut got = String::new();
    let mut want = String::new();
    let mut numeric = Vec::new();
    let mut lost = None;
    for m in &ms {
        let mut r = Report { name: m.name, calls: 0, differ: Vec::new() };
        let mut differ = 0usize;
        (m.inputs)(&mut |a| {
            if lost.is_some() {
                return;
            }
            if binary {
                let present = match batch::read_answer(&mut reader, &mut numeric) {
                    Ok(Some(v)) => v,
                    Ok(None) => { lost = Some("the mirror stopped answering".into()); return; }
                    Err(e) => { lost = Some(e.to_string()); return; }
                };
                r.calls = r.calls.saturating_add(1);
                let expected = (m.model)(a);
                if !present || expected.as_deref() != Some(numeric.as_slice()) {
                    differ = differ.saturating_add(1);
                    if r.differ.len() < 5 {
                        let display = |v: Option<&[i64]>| match v {
                            Some(v) => v.iter().map(i64::to_string).collect::<Vec<_>>().join(" "),
                            None => "outside".into(),
                        };
                        r.differ.push(format!("{}: lean {}, model {}", line(m.name, a),
                            display(present.then_some(numeric.as_slice())), display(expected.as_deref())));
                    }
                }
                return;
            }
            match read_answer(&mut reader, &mut got) {
                Ok(true) => {}
                Err(e) => { lost = Some(e.to_string()); return; }
                Ok(false) => { lost = Some("the mirror stopped answering".into()); return; }
            }
            r.calls = r.calls.saturating_add(1);
            if let Err(e) = answer_into(m, a, &mut want) {
                lost = Some(e.to_string());
                return;
            }
            // (a mirror's inputs are its domain: an answer of neither side is a malformed input,
            // which would hide every difference)
            if got != want || want == "outside" {
                differ = differ.saturating_add(1);
                if r.differ.len() < 5 {
                    r.differ.push(format!("{}: lean {got}, model {want}", line(m.name, a)));
                }
            }
        });
        if differ > r.differ.len() {
            r.differ.push(format!("({differ} in all)"));
        }
        if lost.is_none() && r.calls == 0 {
            lost = Some(format!("{}: mirror has no inputs", m.name));
        }
        if lost.is_none() {
            report(r);
        }
    }
    // Require exactly one answer per input. Close the pipe on a protocol error
    // so a child blocked writing extra answers cannot keep the writer waiting.
    if lost.is_none() {
        lost = if binary {
            match batch::read_answer(&mut reader, &mut numeric) {
                Ok(None) => None,
                Ok(Some(_)) => Some("unexpected extra mirror answer".into()),
                Err(e) => Some(e.to_string()),
            }
        } else { match read_answer(&mut reader, &mut got) {
            Ok(false) => None,
            Ok(true) => Some(format!("unexpected extra mirror answer: {got}")),
            Err(e) => Some(e.to_string()),
        }};
    }
    drop(reader);
    if lost.is_some() {
        if let Err(e) = child.kill() {
            eprintln!("stopping {exe}: {e}");
        }
    }
    let fed = writer.join().map_err(|p| format!("the writer panicked: {p:?}"))?;
    let status = child.wait().map_err(|e| e.to_string())?;
    if let Some(e) = lost {
        return Err(e);
    }
    fed.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("{exe}: {status}"));
    }
    Ok(())
}

/// `--pending <record> <spec/lean> <list>`: writes the names of the mirrors Lean has to answer to
/// `list`, and keeps in `record` only the lines that still hold
fn pending(record: &str, specs: &str, list: &str) -> Result<(usize, usize), String> {
    let all = selected_mirrors(None, (0, 1));
    if all.is_empty() {
        return Err("no mirror".into());
    }
    let sources = record::sources(std::path::Path::new(specs))?;
    let old = match std::fs::read_to_string(record) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{record}: {e}")),
    };
    let (held, pending) = record::split(&old, sources, &all);
    let text = |lines: &mut dyn Iterator<Item = &str>| lines.map(|l| format!("{l}\n")).collect::<String>();
    std::fs::write(record, text(&mut held.iter().map(String::as_str))).map_err(|e| format!("{record}: {e}"))?;
    std::fs::write(list, text(&mut pending.iter().map(|m| m.name))).map_err(|e| format!("{list}: {e}"))?;
    Ok((held.len(), pending.len()))
}

/// `--listed <mirror> <spec/lean> <list> <index> <count> <out>`: the shard's share of the listed
/// mirrors through Lean, the record line of each that agreed written to `out`
fn listed(exe: &str, specs: &str, list: &str, shard: (usize, usize), out: &str) -> i32 {
    let run = || -> Result<(usize, usize), String> {
        let sources = record::sources(std::path::Path::new(specs))?;
        let names = std::fs::read_to_string(list).map_err(|e| format!("{list}: {e}"))?;
        let all = selected_mirrors(None, (0, 1));
        let chosen = names.lines()
            .map(|n| all.iter().copied().find(|m| m.name == n).ok_or_else(|| format!("{list}: no mirror {n}")))
            .collect::<Result<Vec<_>, _>>()?;
        let ms = balanced_shards(chosen, shard.1).into_iter().nth(shard.0).unwrap_or_default();
        let mut agreed = Vec::new();
        let mut bad = 0usize;
        compare_wire(exe, ms.clone(), true, |r| {
            print(&r);
            if r.differ.is_empty() {
                agreed.push(r.name);
            } else {
                bad = bad.saturating_add(1);
            }
        })?;
        let lines = ms.iter().filter(|m| agreed.contains(&m.name)).map(|m| record::line(sources, m) + "\n").collect::<String>();
        std::fs::write(out, lines).map_err(|e| format!("{out}: {e}"))?;
        Ok((ms.len(), bad))
    };
    match run() {
        Ok((checked, bad)) => {
            println!("{checked} mirrors, {bad} differ from the model");
            i32::from(bad > 0)
        }
        Err(e) => {
            eprintln!("{e}");
            2
        }
    }
}

fn print(r: &Report) {
    let state = if r.differ.is_empty() { "same" } else { "DIFFER" };
    println!("{} {} calls {state}", r.name, r.calls);
    for d in &r.differ {
        println!("  {d}");
    }
}

pub fn main(args: &[&str]) -> i32 {
    match args {
        ["--pending", record, specs, list] => {
            return match pending(record, specs, list) {
                Ok((held, pending)) => {
                    println!("{held} mirrors recorded, {pending} pending");
                    0
                }
                Err(e) => {
                    eprintln!("{e}");
                    2
                }
            };
        }
        ["--listed", exe, specs, list, index, count, out] => {
            return match (index.parse::<usize>(), count.parse::<usize>()) {
                (Ok(index), Ok(count)) if index < count => listed(exe, specs, list, (index, count), out),
                _ => {
                    eprintln!("invalid Lean shard: {index} of {count}");
                    2
                }
            };
        }
        _ => {}
    }
    let (exe, only, shard, balanced, binary) = match args {
        [exe] => (*exe, None, (0, 1), false, false),
        [exe, only] => (*exe, Some(*only), (0, 1), false, false),
        [exe, mode @ ("--shard" | "--balanced-shard" | "--batch-shard"), index, count, filter @ ..] if filter.len() <= 1 => {
            let (Ok(index), Ok(count)) = (index.parse::<usize>(), count.parse::<usize>()) else {
                eprintln!("invalid Lean shard: {index} of {count}");
                return 2;
            };
            if index >= count {
                eprintln!("invalid Lean shard: {index} of {count}");
                return 2;
            }
            (*exe, filter.first().copied(), (index, count), *mode != "--shard", *mode == "--batch-shard")
        }
        _ => {
            eprintln!("usage: kikizake lean <mirror> [--shard|--balanced-shard|--batch-shard <zero-based index> <count>] [mirror name prefix]");
            return 2;
        }
    };
    let mut checked = 0usize;
    let mut bad = 0usize;
    let ms = if balanced {
        let all = selected_mirrors(only, (0, 1));
        balanced_shards(all, shard.1).into_iter().nth(shard.0).unwrap_or_default()
    } else {
        selected_mirrors(only, shard)
    };
    let result = compare_wire(exe, ms, binary, |r| {
        checked = checked.saturating_add(1);
        print(&r);
        bad = bad.saturating_add(usize::from(!r.differ.is_empty()));
    });
    if let Err(e) = result {
        eprintln!("{e}");
        return 2;
    }
    println!("{checked} mirrors, {bad} differ from the model");
    i32::from(bad > 0)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reused_protocol_buffers_match_line_protocol() {
        for args in [&[][..], &[i64::MIN, 0, i64::MAX][..], &[1, -1][..]] {
            let mut sent = Vec::new();
            write_request(&mut sent, "mirror", args).expect("encode");
            assert_eq!(sent, format!("{}\n", line("mirror", args)).as_bytes());
        }
        for input in [&b"a\r\n\nlast\r"[..], &b"\xff\n"[..], &b""[..]] {
            let mut old = input.lines();
            let mut reader = input;
            let mut buf = String::new();
            loop {
                let next = old.next();
                let got = read_answer(&mut reader, &mut buf);
                match next {
                    Some(Ok(expected)) => {
                        assert!(got.expect("read"));
                        assert_eq!(buf, expected);
                    }
                    Some(Err(expected)) => {
                        assert_eq!(got.expect_err("invalid input").kind(), expected.kind());
                        break;
                    }
                    None => {
                        assert!(!got.expect("EOF"));
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn reused_answer_buffer_handles_empty_and_outside() {
        let m = Mirror {
            name: "probe", lean: "", domain: Domain::Every("probe"),
            inputs: |_| {},
            model: |args| if args == [0] { None } else { Some(args.to_vec()) },
        };
        let mut buf = String::new();
        for args in [&[i64::MIN, i64::MAX][..], &[0][..], &[][..], &[1][..]] {
            answer_into(&m, args, &mut buf).expect("format");
            let expected = if args == [0] { "outside".into() } else {
                args.iter().map(i64::to_string).collect::<Vec<_>>().join(" ")
            };
            assert_eq!(buf, expected);
        }
    }

    #[test]
    fn balanced_shards_partition_without_dropping_unknown_mirrors() {
        assert_eq!(weight("future.mirror"), 6);
        for filter in [None, Some("gp."), Some("dxgi.present")] {
            let all = selected_mirrors(filter, (0, 1));
            let mut expected = all.iter().map(|m| m.name).collect::<Vec<_>>();
            expected.sort_unstable();
            for count in [1, 2, 4, 5] {
                let shards = balanced_shards(all.clone(), count);
                assert_eq!(shards.len(), count.min(all.len()));
                let mut actual = shards.iter().flatten().map(|m| m.name).collect::<Vec<_>>();
                actual.sort_unstable();
                assert_eq!(actual, expected);
                let loads = shards.iter().map(|s| s.iter().map(|m| weight(m.name)).sum::<u64>()).collect::<Vec<_>>();
                let max = loads.iter().max().copied().unwrap_or(0);
                let min = loads.iter().min().copied().unwrap_or(0);
                let heaviest = all.iter().map(|m| weight(m.name)).max().unwrap_or(0);
                assert!(max.saturating_sub(min) <= heaviest);
            }
        }
    }

    #[test]
    fn lean_shards_partition_the_selected_mirrors() {
        for filter in [None, Some("gp."), Some("dxgi.present")] {
            let mut every = selected_mirrors(filter, (0, 1)).iter().map(|m| m.name).collect::<Vec<_>>();
            every.sort_unstable();
            for count in [1, 2, 4, 5] {
                let mut sharded = (0..count).flat_map(|index| selected_mirrors(filter, (index, count)))
                    .map(|m| m.name).collect::<Vec<_>>();
                sharded.sort_unstable();
                assert_eq!(sharded, every, "filter {filter:?}, {count} shards");
            }
        }
    }
}
